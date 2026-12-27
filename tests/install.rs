//! Runs `scripts/install.sh` in a scratch checkout with `curl`, `uname` and
//! `cargo` replaced by stubs, so no test touches the network or the toolchain.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

const NAME: &str = "herdr-worktree-hooks-plugin";
const UPSTREAM: &str = "https://github.com/m1sk9/herdr-worktree-hooks-plugin.git";

struct Checkout {
    dir: TempDir,
    platform: (&'static str, &'static str),
}

impl Checkout {
    /// A checkout as `herdr plugin install` leaves it, whose stubbed `curl`
    /// serves the files in `served/`.
    fn new(origin: Option<&str>) -> Self {
        let checkout = Self {
            dir: tempfile::tempdir().unwrap(),
            platform: ("Linux", "x86_64"),
        };
        for dir in ["bin", "served", "repo/scripts"] {
            fs::create_dir_all(checkout.path(dir)).unwrap();
        }
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        fs::copy(
            source.join("scripts/install.sh"),
            checkout.path("repo/scripts/install.sh"),
        )
        .unwrap();
        fs::write(
            checkout.path("repo/herdr-plugin.toml"),
            "version = \"1.2.3\" # comment\n",
        )
        .unwrap();
        checkout.git(&["init", "--quiet"]);
        if let Some(origin) = origin {
            checkout.git(&["remote", "add", "origin", origin]);
        }

        checkout.stub(
            "curl",
            r#"for last; do :; done
echo "$last" >> "$STUB_DIR/urls"
while [ "$1" != "-o" ]; do shift; done
cp "$STUB_DIR/served/${last##*/}" "$2" 2>/dev/null || exit 22"#,
        );
        checkout
    }

    fn with_release(self, target: &str) -> Self {
        let archive = format!("{NAME}-{target}.tar.gz");
        fs::write(self.path("served").join(NAME), "prebuilt").unwrap();
        self.shell(&format!(
            "tar -czf {archive} {NAME} && rm {NAME} && \
             {{ sha256sum {archive} 2>/dev/null || shasum -a 256 {archive}; }} > {archive}.sha256"
        ));
        self
    }

    fn with_cargo(self) -> Self {
        self.stub(
            "cargo",
            &format!("echo \"$*\" > \"$STUB_DIR/cargo-args\"\nmkdir -p target/release\nprintf built > target/release/{NAME}\nchmod +x target/release/{NAME}"),
        );
        self
    }

    fn on(mut self, os: &'static str, arch: &'static str) -> Self {
        self.platform = (os, arch);
        self
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.dir.path().join(relative)
    }

    fn stub(&self, name: &str, body: &str) {
        let path = self.path("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new("git")
            .args(args)
            .current_dir(self.path("repo"))
            .status()
            .unwrap();
        assert!(status.success());
    }

    fn shell(&self, script: &str) {
        let status = Command::new("sh")
            .args(["-c", script])
            .current_dir(self.path("served"))
            .status()
            .unwrap();
        assert!(status.success());
    }

    fn install(&self) -> Output {
        let (os, arch) = self.platform;
        self.stub(
            "uname",
            &format!("case \"$1\" in -s) echo {os} ;; -m) echo {arch} ;; esac"),
        );
        // Why only the system directories: a cargo installed on this machine
        // must not stand in for one the test did not provide.
        let output = Command::new("/bin/sh")
            .arg("scripts/install.sh")
            .current_dir(self.path("repo"))
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", self.path("bin").display()),
            )
            .env("STUB_DIR", self.dir.path())
            .env("GIT_CEILING_DIRECTORIES", self.dir.path())
            .output()
            .unwrap();
        println!("{}", String::from_utf8_lossy(&output.stderr));
        output
    }

    fn installed(&self) -> Option<String> {
        let binary = self.path("repo/target/release").join(NAME);
        let mode = fs::metadata(&binary).ok()?.permissions().mode();
        assert_ne!(mode & 0o111, 0, "the installed binary is not executable");
        fs::read_to_string(binary).ok()
    }

    fn requested_urls(&self) -> String {
        fs::read_to_string(self.path("urls")).unwrap_or_default()
    }
}

#[test]
fn every_released_platform_installs_its_prebuilt_binary() {
    for (os, arch, target) in [
        ("Darwin", "arm64", "aarch64-apple-darwin"),
        ("Linux", "x86_64", "x86_64-unknown-linux-musl"),
        ("Linux", "aarch64", "aarch64-unknown-linux-musl"),
    ] {
        let checkout = Checkout::new(Some(UPSTREAM))
            .with_release(target)
            .on(os, arch);

        assert!(checkout.install().status.success());
        assert_eq!(checkout.installed().as_deref(), Some("prebuilt"));
        assert!(checkout.requested_urls().starts_with(&format!(
            "https://github.com/m1sk9/{NAME}/releases/download/v1.2.3/{NAME}-{target}.tar.gz\n"
        )));
    }
}

#[test]
fn a_checksum_mismatch_fails_even_when_cargo_is_available() {
    let target = "x86_64-unknown-linux-musl";
    let checkout = Checkout::new(Some(UPSTREAM))
        .with_release(target)
        .with_cargo();
    let sum = checkout.path(&format!("served/{NAME}-{target}.tar.gz.sha256"));
    fs::write(sum, format!("{}  {NAME}-{target}.tar.gz\n", "0".repeat(64))).unwrap();

    assert!(!checkout.install().status.success());
    assert_eq!(checkout.installed(), None);
}

#[test]
fn a_missing_release_is_built_from_the_locked_source() {
    let checkout = Checkout::new(Some(UPSTREAM)).with_cargo();

    assert!(checkout.install().status.success());
    assert_eq!(checkout.installed().as_deref(), Some("built"));
    let args = fs::read_to_string(checkout.path("cargo-args")).unwrap();
    assert_eq!(args.trim(), "build --release --locked --target-dir target");
}

#[test]
fn an_archive_without_a_checksum_file_is_not_installed() {
    let target = "x86_64-unknown-linux-musl";
    let checkout = Checkout::new(Some(UPSTREAM))
        .with_release(target)
        .with_cargo();
    fs::remove_file(checkout.path(&format!("served/{NAME}-{target}.tar.gz.sha256"))).unwrap();

    assert!(checkout.install().status.success());
    assert_eq!(checkout.installed().as_deref(), Some("built"));
}

#[test]
fn an_unsupported_platform_is_built_from_source_without_a_download() {
    let checkout = Checkout::new(Some(UPSTREAM))
        .with_cargo()
        .on("Darwin", "x86_64");

    assert!(checkout.install().status.success());
    assert_eq!(checkout.installed().as_deref(), Some("built"));
    assert_eq!(checkout.requested_urls(), "");
}

#[test]
fn without_cargo_the_fallback_fails_and_says_what_is_missing() {
    for checkout in [
        Checkout::new(Some(UPSTREAM)),
        Checkout::new(Some(UPSTREAM)).on("Linux", "riscv64"),
    ] {
        let output = checkout.install();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("cargo not found"));
        assert_eq!(checkout.installed(), None);
    }
}

#[test]
fn a_fork_downloads_from_its_own_releases() {
    for origin in [
        "https://github.com/someone/my-hooks.git",
        "https://github.com/someone/my-hooks",
        "git@github.com:someone/my-hooks.git",
        "ssh://git@github.com/someone/my-hooks.git",
    ] {
        let checkout = Checkout::new(Some(origin)).with_release("x86_64-unknown-linux-musl");

        assert!(checkout.install().status.success());
        assert_eq!(checkout.installed().as_deref(), Some("prebuilt"));
        assert!(
            checkout
                .requested_urls()
                .starts_with("https://github.com/someone/my-hooks/releases/download/v1.2.3/")
        );
    }
}

#[test]
fn a_checkout_without_a_github_origin_never_downloads_the_upstream_binary() {
    for origin in [None, Some("https://example.com/someone/my-hooks.git")] {
        let checkout = Checkout::new(origin)
            .with_release("x86_64-unknown-linux-musl")
            .with_cargo();

        assert!(checkout.install().status.success());
        assert_eq!(checkout.installed().as_deref(), Some("built"));
        assert_eq!(checkout.requested_urls(), "");
    }
}
