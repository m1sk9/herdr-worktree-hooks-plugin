#!/bin/sh
# Run by herdr as this plugin's [[build]] step during `herdr plugin install`.
# herdr invokes argv commands directly (no shell expansion), and build steps
# get none of the runtime plugin env vars, so version and repository are read
# from the checkout instead of relying on injected context.
set -eu

name="herdr-worktree-hooks-plugin"
binary="target/release/${name}"

build_from_source() {
	echo "$1; building from source instead" >&2
	if ! command -v cargo >/dev/null 2>&1; then
		echo "error: cargo not found; install Rust (https://rustup.rs) and retry" >&2
		exit 1
	fi
	# The user's cargo config may redirect the output, but herdr-plugin.toml
	# runs the binary from this fixed path.
	unset CARGO_BUILD_TARGET
	cargo build --release --locked --target-dir target
	if [ ! -x "${binary}" ]; then
		echo "error: cargo did not produce ${binary}; check build.target in your cargo config" >&2
		exit 1
	fi
	exit 0
}

# Why the origin remote and not a fixed name: a fork that keeps the version
# would otherwise silently install the upstream binary instead of its own code.
origin="$(git config --get remote.origin.url 2>/dev/null || true)"
repo="$(printf '%s\n' "${origin}" |
	sed -nE 's#^(https://|ssh://git@|git@)github\.com[/:]([^/]+/[^/]+)$#\2#p' |
	sed 's#\.git$##')"
if [ -z "${repo}" ]; then
	build_from_source "no GitHub origin to download a release from"
fi

version="$(grep -m1 '^version = ' herdr-plugin.toml | cut -d'"' -f2)"
tag="v${version}"

platform="$(uname -s) $(uname -m)"
case "${platform}" in
"Darwin arm64") target="aarch64-apple-darwin" ;;
"Linux x86_64") target="x86_64-unknown-linux-musl" ;;
"Linux aarch64") target="aarch64-unknown-linux-musl" ;;
*) build_from_source "no prebuilt binary for ${platform}" ;;
esac

archive="${name}-${target}.tar.gz"
base_url="https://github.com/${repo}/releases/download/${tag}"

tmp_dir="$(mktemp -d)"
trap 'rm -rf "${tmp_dir}"' EXIT

for file in "${archive}" "${archive}.sha256"; do
	if ! curl -fsSL --retry 2 -o "${tmp_dir}/${file}" "${base_url}/${file}"; then
		build_from_source "could not download ${base_url}/${file}"
	fi
done

# Why a mismatch is fatal rather than a reason to build: it means the download
# was corrupted or tampered with, which must not go unnoticed.
# The checksum file holds a bare filename (see release.yaml's `Generate
# checksums` step), so verification must run from the directory it was
# downloaded into.
(
	cd "${tmp_dir}"
	if command -v sha256sum >/dev/null 2>&1; then
		sha256sum -c "${archive}.sha256"
	else
		shasum -a 256 -c "${archive}.sha256"
	fi
) || {
	echo "error: checksum verification failed for ${base_url}/${archive}" >&2
	exit 1
}

tar -xzf "${tmp_dir}/${archive}" -C "${tmp_dir}"

mkdir -p target/release
mv "${tmp_dir}/${name}" "${binary}"
chmod +x "${binary}"
