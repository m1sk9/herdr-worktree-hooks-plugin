# herdr-worktree-hooks-plugin

[![Apache License 2.0](https://img.shields.io/github/license/m1sk9/herdr-worktree-hooks-plugin?color=%239944ee)](https://github.com/m1sk9/herdr-worktree-hooks-plugin/blob/main/LICENSE)

> [!WARNING]
> **This plugin is no longer maintained, and this repository is archived.**
> There will be no more fixes, releases or support. It keeps working as it is, and it can still be installed, but a future herdr release may break it.
>
> - **Last tested** on 2026-12-27 with herdr v0.8.0, v0.9.5 (the latest stable release at the time) and the preview build `preview-2026-12-05-47171967debc`.
> - **Known limitations** are listed [below](#known-limitations).
> - **To build it yourself**, see [Build from source](#build-from-source).
> - **To change or fix it**, fork it: see [Continue in a fork](#continue-in-a-fork).

A [herdr](https://herdr.dev) plugin that seeds a newly created git worktree from its main checkout: it copies gitignored files such as `.env` and then runs any setup commands you configure. When herdr removes the worktree, it runs any cleanup commands you configure.

```shell
herdr plugin install m1sk9/herdr-worktree-hooks-plugin
```

[_Requires herdr v0.8.0_](https://github.com/herdrdev/herdr/releases/tag/v0.8.0)

## Features

- **Copies, never links.** The worktree gets its own file.
- **Never overwrites.** A file that already exists in the worktree is left alone.
- **Runs once per worktree.** Overlapping events cannot cause a double apply.

## Install

```
herdr plugin install m1sk9/herdr-worktree-hooks-plugin
```

`[[build]]` downloads a prebuilt binary from the matching GitHub Release and verifies its checksum; no Rust toolchain is needed. Prebuilt: macOS (aarch64) and Linux (x86_64, aarch64; both musl-linked).

If there is no prebuilt binary for your platform, or it cannot be downloaded, `[[build]]` compiles the plugin instead, which needs `git` and [`cargo`](https://rustup.rs). A checksum mismatch always fails the install.

Archived repositories are left out of herdr's [plugin marketplace](https://herdr.dev/docs/marketplace/), so the plugin is not listed there any more. `herdr plugin install` and `herdr plugin update` (herdr v0.9.4 or later) do not depend on that listing.

### Build from source

`herdr plugin link` does *not* run `[[build]]`, so build first. In a clone of this repository:

```
cargo build --release --locked
herdr plugin link .
herdr plugin list
herdr plugin action invoke m1sk9.worktree-hooks.seed
```

With rustup, the Rust version pinned in [`rust-toolchain.toml`](rust-toolchain.toml) is installed automatically. Installing over a linked plugin is refused, so run `herdr plugin unlink m1sk9.worktree-hooks` before going back to `herdr plugin install`.

The `seed` action is needed after linking because the `[[startup]]` hook only runs at session start — without it, worktrees that already exist stay unclaimed until herdr restarts.

End-to-end tests drive a real herdr server. Each test starts its own server under a throwaway `HOME`, so running them inside a herdr session leaves that session alone:

```
cargo test --test e2e -- --ignored
```

They use `herdr` from `PATH`; set `HERDR_E2E_BIN` to test against another binary.

## Configure

```
herdr plugin config-dir m1sk9.worktree-hooks
```

Drop a `config.toml` in that directory. See [`config.example.toml`](config.example.toml) for the full set of keys.

```toml
shell = "/bin/zsh"

[defaults]
copy = [".env", ".env.local"]

[repos.my-app]
copy = [".env.test"]
run = ["pnpm install --frozen-lockfile"]
```

With no config file at all, the plugin copies `.env` and `.env.local`.

### `copy`

Paths relative to the main checkout. Globs are not supported. A path that is absolute or contains `..` is rejected. Parent directories are created as needed, so `config/secrets.yml` works.

A directory is merged file by file: files that already exist in the worktree (tracked ones included) are kept, and only the missing ones are copied. So `copy = ["config"]` seeds the gitignored files under `config/` without touching the rest.

- An entry that is itself a symlink is followed, and its target is copied.
- A symlink *inside* a copied directory is recreated as the same symlink, never followed. This keeps cycles and links leading out of the repository harmless, but an absolute link into the main checkout ends up shared with it.
- FIFOs, sockets and device files are skipped and logged.
- A subdirectory containing `.git` (another worktree or a submodule) is its own checkout and is skipped and logged.
- A file that disappears from the main checkout while it is being copied is logged as missing instead of failing the run.

A directory entry holding more than `max_files` files (default 10,000, counted before anything is copied) is skipped as a whole and logged; the other entries and `run` still go ahead. Trees such as `node_modules` are meant to be rebuilt with `run` (for example `pnpm install`), not copied. Raise `max_files` in `[defaults]` or a `[repos.*]` section if a large directory really should be copied.

### `run`

Shell command strings executed in the new worktree, in order, with:

| Variable | Value |
| --- | --- |
| `MAIN` | main checkout (herdr's `repo_root`) |
| `WORKTREE` | new worktree (herdr's `checkout_path`) |
| `REPO` | repository name |
| `BRANCH` | branch name, empty if detached |
| `EVENT` | the herdr event that triggered the run |

A non-zero exit fails the run and releases the claim, so the next event retries.

### `cleanup`

Shell command strings executed in order after herdr has removed a worktree, for undoing what the worktree left outside itself (caches, per-path registrations, and so on). They get the same variables as `run`, except:

| Variable | Value |
| --- | --- |
| `WORKTREE` | the removed worktree's path, which no longer exists |
| `BRANCH` | the branch from the removal event, empty if detached; it cannot be read back from the deleted checkout, so guard paths built from it (`test -n "$BRANCH" && ...`) |
| `EVENT` | `worktree.removed` |

The working directory is the main checkout. If the main checkout no longer exists, no cleanup command runs and the run fails, because relative paths would otherwise resolve somewhere unintended. `[repos.*]` entries are appended to `[defaults]` exactly like `run`.

A failing command is logged and the remaining ones still run; the run then exits non-zero so the failure shows up in `herdr plugin log list`. The removal itself has already happened and is not undone.

Cleanup only follows a removal done through herdr (the sidebar's delete or `herdr worktree remove`), which emits `worktree.removed`. Running `git worktree remove` yourself, or merely closing the workspace, does not trigger it.

## How it decides to run

The plugin subscribes to `worktree.created` and `workspace.created`. On herdr 0.8.0 the sidebar's New Worktree emits both within the same millisecond, and which one arrives first is a race, so both are handled and the paths are taken from whichever payload the winner carries. A payload that names only a workspace
id is resolved through `herdr workspace get`.

Two guards keep repeat firings harmless:

1. A `[[startup]]` hook claims every worktree that already exists when the session starts, and deletes the claims of checkouts that are gone.
2. Outside of `worktree.created`, the checkout must have been created within `fresh_window_secs` (default 300) — otherwise opening an *existing* worktree, which also emits `workspace.created`, would look like a new one.

Each worktree is then claimed with an `O_EXCL` file under `$HERDR_PLUGIN_STATE_DIR/claims/` (on macOS, `~/.local/state/herdr/plugins/m1sk9.worktree-hooks/claims/`). The first event wins; the rest log a skip.
The claim is keyed by the checkout's path (with symlinks resolved, since herdr does not always spell the same checkout the same way) and its filesystem identity (device, inode and, where available, creation time), so a worktree removed and recreated at the same path is treated as new. When herdr removes a worktree, its claims are deleted as well.

Only `worktree.created` reports the branch, so `$BRANCH` is read back with `git rev-parse` when the winning event did not carry it.

The main checkout itself (`is_linked_worktree = false`) is always skipped.

`worktree.removed` is handled separately: it fires exactly once per removal, so `cleanup` runs without the freshness window or a claim, and it runs even for worktrees the plugin never applied to. Before cleanup, it deletes every claim that recorded the removed checkout, except the claim of a checkout already recreated at the same path.

## Re-running by hand

The workspace action **Apply worktree hooks** re-applies to the focused workspace, claim or no claim:

```
herdr plugin action invoke m1sk9.worktree-hooks.apply
```

Existing files are still never overwritten.

## Troubleshooting

Every invocation logs the event name and the paths it resolved before deciding anything, which makes the log a usable event probe:

```
herdr plugin log list --plugin m1sk9.worktree-hooks
```

## Known limitations

- **Linux: a recreated worktree can be skipped.** The prebuilt (musl) binaries cannot read a checkout's creation time. If you remove a worktree outside herdr (for example with `git worktree remove`) and recreate it at the same path in the same herdr session, the filesystem may reuse the inode, and the new checkout looks already applied. Run **Apply worktree hooks** in that case. Worktrees removed through herdr are not affected.
- **Updating from 0.2.2 or earlier during a session can apply hooks twice.** Claims of those versions are not recognised, so reopening a worktree younger than `fresh_window_secs` runs `run` again. Run the `seed` action right after such an update, or restart herdr. Files are never overwritten either way.
- **It depends on herdr's plugin interface**: the events `worktree.created`, `workspace.created` and `worktree.removed`, the `repo_root`, `checkout_path` and `is_linked_worktree` fields in their payloads, the JSON printed by `herdr workspace list` and `herdr workspace get`, and the `HERDR_*` variables. If herdr renames one of these, hooks stop running; `herdr plugin log list --plugin m1sk9.worktree-hooks` shows what the plugin received.

## Continue in a fork

The license allows it, and a fork installs without any change:

```
herdr plugin install <owner>/<fork>
```

The install script takes the repository from the checkout's `origin`, so it never installs this repository's binary for a fork. Until the fork has a release of its own with binaries, it builds from source.

- **Check your changes** with `cargo test` and the end-to-end tests above. To test another herdr version in CI, change `HERDR_VERSION` and `HERDR_SHA256` in [`ci.yaml`](.github/workflows/ci.yaml).
- **Enable GitHub Actions** in the fork; it is off by default.
- **To publish binaries**, [`release.yaml`](.github/workflows/release.yaml) runs release-please with a GitHub App (the `CLIENT_ID` and `PRIVATE_KEY` secrets). Create your own app, or replace that token with `github.token` and allow Actions to create pull requests in the repository settings.
- **Keep the plugin `id`** in `herdr-plugin.toml` if existing users should keep their config and state. With another `id`, both plugins can be installed at once and would both act on every worktree.

## LICENSE

herdr-worktree-hooks-plugin is published under [Apache License 2.0](./LICENSE).

<sub>
    ® 2026 m1sk9
</sub>
