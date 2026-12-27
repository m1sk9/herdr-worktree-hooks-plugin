mod actions;
mod claim;
mod config;
mod event;
mod herdr;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use claim::ClaimStore;
use config::Config;
use event::WorktreeTarget;

/// The event that unambiguously means "this worktree did not exist a moment
/// ago". Every other subscribed event needs the freshness guard.
const CREATED_EVENT: &str = "worktree.created";
const REMOVED_EVENT: &str = "worktree.removed";

macro_rules! log {
    ($($arg:tt)*) => { println!("[worktree-hooks] {}", format!($($arg)*)) };
}

fn main() {
    if let Err(message) = run() {
        eprintln!("[worktree-hooks] error: {message}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("on-event") => on_event(),
        Some("on-removed") => on_removed(),
        Some("seed") => seed(),
        Some("apply") => apply(args.iter().any(|a| a == "--force")),
        Some(other) => Err(format!("unknown subcommand {other:?}")),
    }
}

/// Fires for every subscribed event. Logs what it saw before deciding anything,
/// so `herdr plugin log list` doubles as an event probe.
fn on_event() -> Result<(), String> {
    let event_name = env_string("HERDR_PLUGIN_EVENT").unwrap_or_else(|| "unknown".to_string());
    let payload = parse_payload();

    let target = event::resolve_target(
        payload.as_ref(),
        env_string("HERDR_WORKSPACE_ID").as_deref(),
        herdr::workspace_get,
    )?;

    let Some(target) = target else {
        log!("event={event_name} no worktree in scope");
        return Ok(());
    };
    log_target(&event_name, &target);

    if !target.is_linked_worktree {
        log!("skip: main checkout, not a linked worktree");
        return Ok(());
    }

    let config = Config::load(env_path("HERDR_PLUGIN_CONFIG_DIR").as_deref())?;
    let store = ClaimStore::new(&require_state_dir()?).map_err(|e| e.to_string())?;

    if event_name != CREATED_EVENT && !is_fresh(&target.checkout_path, config.fresh_window_secs()) {
        log!(
            "skip: {event_name} on a checkout older than {}s",
            config.fresh_window_secs()
        );
        return Ok(());
    }
    if !store
        .try_acquire(&target.checkout_path)
        .map_err(|e| e.to_string())?
    {
        // Why not `?`: the checkout can vanish after the claim check, and that
        // must not turn a skip into a failed run.
        let claim = store.claim_path(&target.checkout_path).map_or_else(
            |e| format!("unresolved: {e}"),
            |path| path.display().to_string(),
        );
        log!("skip: already applied to this worktree (claim: {claim})");
        return Ok(());
    }

    apply_to(&config, &target, &event_name).inspect_err(|_| {
        log!("{}", release_for_retry(&store, &target.checkout_path));
    })
}

fn release_for_retry(store: &ClaimStore, checkout_path: &str) -> String {
    match store.release(checkout_path) {
        Ok(()) => "released the claim so the next event retries".to_string(),
        Err(e) => format!("could not release the claim, so later events will skip: {e}"),
    }
}

/// Why not through `on_event`: the checkout is already gone, so neither the
/// freshness check nor the claim can stat it, and the closed workspace can no
/// longer be fetched back from herdr.
fn on_removed() -> Result<(), String> {
    let Some(target) = parse_payload().as_ref().and_then(event::find_target) else {
        log!("event={REMOVED_EVENT} no worktree provenance in the payload; nothing to clean up");
        return Ok(());
    };
    log_target(REMOVED_EVENT, &target);

    if !target.is_linked_worktree {
        log!("skip: main checkout, not a linked worktree");
        return Ok(());
    }

    match (release_claims(&target.checkout_path), run_cleanup(&target)) {
        (Err(released), Err(cleaned)) => Err(format!("{released}; {cleaned}")),
        (released, cleaned) => released.and(cleaned),
    }
}

/// Why not leave the claims to `seed`: on builds without a birth time a
/// checkout recreated at the same path can reuse the old inode and would match
/// the stale claim, and nothing else ever removes these files.
fn release_claims(checkout_path: &str) -> Result<(), String> {
    let Some(state_dir) = env_path("HERDR_PLUGIN_STATE_DIR") else {
        log!("HERDR_PLUGIN_STATE_DIR is not set; claims left in place");
        return Ok(());
    };
    let store =
        ClaimStore::new(&state_dir).map_err(|e| format!("could not open the claim store: {e}"))?;
    let released = store
        .release_removed(checkout_path)
        .map_err(|e| format!("could not release the claims: {e}"))?;
    log!("released {released} claim(s) of the removed checkout");
    Ok(())
}

fn run_cleanup(target: &WorktreeTarget) -> Result<(), String> {
    let config = Config::load(env_path("HERDR_PLUGIN_CONFIG_DIR").as_deref())?;
    let resolved = config.resolve(&target.repo_name, &target.repo_root);
    if resolved.cleanup.is_empty() {
        log!("no cleanup commands configured");
        return Ok(());
    }

    log!("running {} cleanup command(s)", resolved.cleanup.len());
    let failures = actions::run_cleanup(&config.shell(), target, REMOVED_EVENT, &resolved.cleanup)?;
    for failure in &failures {
        log!("cleanup failed: {failure}");
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} of {} cleanup command(s) failed",
            failures.len(),
            resolved.cleanup.len()
        ))
    }
}

fn log_target(event_name: &str, target: &WorktreeTarget) {
    log!(
        "event={event_name} checkout={} repo_root={} event_branch={} linked={}",
        target.checkout_path,
        target.repo_root,
        target.branch.as_deref().unwrap_or("-"),
        target.is_linked_worktree
    );
}

/// Runs once per session before any worktree can be created, marking everything
/// that already exists as done — otherwise `workspace.focused` on a restored
/// worktree would look exactly like a brand new one.
fn seed() -> Result<(), String> {
    let store = ClaimStore::new(&require_state_dir()?).map_err(|e| e.to_string())?;
    let targets = event::find_targets(&herdr::workspace_list()?);

    let mut seeded = 0;
    for target in targets.iter().filter(|t| t.is_linked_worktree) {
        match store.try_acquire(&target.checkout_path) {
            Ok(true) => seeded += 1,
            Ok(false) => {}
            // Why only NotFound: a workspace can outlive its checkout, but any
            // other error (e.g. an unwritable claim store) must fail the seed.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                log!("could not seed {}: {e}", target.checkout_path)
            }
            Err(e) => return Err(e.to_string()),
        }
    }
    log!(
        "seeded {seeded} existing worktree(s) as already applied ({} open)",
        targets.len()
    );

    // Why not `?`: leftover files are harmless, and a failed cleanup must not
    // mark the seeding above as failed.
    match store.prune() {
        Ok(pruned) => log!("pruned {pruned} stale claim(s)"),
        Err(e) => log!("could not prune stale claims: {e}"),
    }
    Ok(())
}

/// Manual escape hatch for the workspace action: re-apply to the focused
/// worktree even though its claim was already taken.
fn apply(force: bool) -> Result<(), String> {
    let workspace_id = env_string("HERDR_WORKSPACE_ID")
        .ok_or("HERDR_WORKSPACE_ID is not set; run this from a workspace action")?;

    let target = event::resolve_target(None, Some(&workspace_id), herdr::workspace_get)?
        .ok_or_else(|| format!("workspace {workspace_id} is not backed by a worktree"))?;
    if !target.is_linked_worktree {
        return Err("this workspace is the main checkout, not a linked worktree".to_string());
    }

    let config = Config::load(env_path("HERDR_PLUGIN_CONFIG_DIR").as_deref())?;
    let store = ClaimStore::new(&require_state_dir()?).map_err(|e| e.to_string())?;
    let acquired = store
        .try_acquire(&target.checkout_path)
        .map_err(|e| e.to_string())?;

    if !acquired && !force {
        log!("skip: already applied to this worktree (use --force to re-run)");
        return Ok(());
    }
    apply_to(&config, &target, "action.apply")
}

fn apply_to(config: &Config, target: &WorktreeTarget, event_name: &str) -> Result<(), String> {
    let resolved = config.resolve(&target.repo_name, &target.repo_root);
    let target = &WorktreeTarget {
        branch: target
            .branch
            .clone()
            .or_else(|| actions::branch_of(&target.checkout_path)),
        ..target.clone()
    };

    let started = Instant::now();
    let report = actions::copy_files(
        Path::new(&target.repo_root),
        Path::new(&target.checkout_path),
        &resolved.copy,
        resolved.max_files,
    )?;
    // Why counts, not paths: a directory entry reports every file it holds.
    log!(
        "copy took {:?}: copied={} skipped_existing={} missing_in_main={:?} skipped_special={:?} skipped_repositories={:?}",
        started.elapsed(),
        report.copied.len(),
        report.skipped_existing.len(),
        report.missing_source,
        report.skipped_special,
        report.skipped_repositories
    );
    if !report.skipped_too_large.is_empty() {
        log!(
            "skipped (more than max_files={} files; rebuild them with `run` instead): {:?}",
            resolved.max_files,
            report.skipped_too_large
        );
    }

    if !resolved.run.is_empty() {
        log!("running {} command(s)", resolved.run.len());
        actions::run_commands(&config.shell(), target, event_name, &resolved.run)?;
    }
    Ok(())
}

/// The claim store is what makes repeated events harmless, so a missing state
/// directory is a hard error rather than a silent fall-through.
fn require_state_dir() -> Result<PathBuf, String> {
    env_path("HERDR_PLUGIN_STATE_DIR")
        .ok_or_else(|| "HERDR_PLUGIN_STATE_DIR is not set".to_string())
}

fn parse_payload() -> Option<serde_json::Value> {
    let raw = env_string("HERDR_PLUGIN_EVENT_JSON")?;
    match serde_json::from_str(&raw) {
        Ok(value) => Some(value),
        Err(e) => {
            log!("HERDR_PLUGIN_EVENT_JSON is not valid JSON ({e}); falling back to a lookup");
            None
        }
    }
}

fn is_fresh(checkout_path: &str, window_secs: u64) -> bool {
    let Ok(metadata) = std::fs::metadata(checkout_path) else {
        return false;
    };
    let Ok(created) = metadata.created().or_else(|_| metadata.modified()) else {
        return false;
    };
    match created.elapsed() {
        Ok(age) => age <= Duration::from_secs(window_secs),
        // A creation time in the future means clock skew, not an old checkout.
        Err(_) => true,
    }
}

fn env_string(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|value| !value.is_empty())
}

fn env_path(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_just_created_checkout_is_fresh() {
        let dir = tempfile::tempdir().unwrap();
        assert!(is_fresh(&dir.path().to_string_lossy(), 300));
    }

    #[test]
    fn a_checkout_outside_the_window_is_not_fresh() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!is_fresh(&dir.path().to_string_lossy(), 0));
    }

    #[test]
    fn a_released_claim_is_reported_as_retryable() {
        let dir = tempfile::tempdir().unwrap();
        let store = ClaimStore::new(&dir.path().join("state")).unwrap();
        let checkout = dir.path().to_string_lossy();
        store.try_acquire(&checkout).unwrap();
        assert_eq!(
            release_for_retry(&store, &checkout),
            "released the claim so the next event retries"
        );
        assert!(store.try_acquire(&checkout).unwrap());
    }

    #[test]
    fn a_claim_that_could_not_be_released_is_not_reported_as_released() {
        let dir = tempfile::tempdir().unwrap();
        let store = ClaimStore::new(dir.path()).unwrap();
        let message = release_for_retry(&store, "/nonexistent/worktree");
        assert!(
            message.starts_with("could not release the claim"),
            "{message}"
        );
    }

    #[test]
    fn a_missing_checkout_is_not_fresh() {
        assert!(!is_fresh("/nonexistent/worktree", 300));
    }
}
