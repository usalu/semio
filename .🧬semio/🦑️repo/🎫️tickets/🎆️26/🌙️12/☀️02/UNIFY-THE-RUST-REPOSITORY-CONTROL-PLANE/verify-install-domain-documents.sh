#!/bin/sh
set -eu
ticket=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$PWD
artifacts="$ticket/🗑️generated"
repo="${SEMIO_TOOL_REPO:-$HOME/.local/bin/repo}"
cli="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli"
name=$1
case "$name" in ""|*[!a-z0-9-]*) exit 2;; esac
export CARGO_INCREMENTAL=0 SEMIO_TICKET_LOCK=graph-doc-lock SEMIO_TICKET_TARGET=optimized
export SEMIO_CROSS_CARGO="${SEMIO_CROSS_CARGO:-$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/cargo}"
python3 "$ticket/verify-native.py" "$name" build --release -p semio-framework-repo-cli --bin repo
mkdir "$artifacts/$name"
cp -c "$artifacts/optimized/release/repo" "$artifacts/$name/repo"
check() {
 SEMIO_TEST_NATIVE_HELP="$1" SEMIO_TEST_ARTIFACT_DIR="$artifacts/art" "$repo" --repo "$root" tools exec --light bun -- test --timeout 30000 "./$cli/🌳️command-tree/🧪️tests/🟦️.ts" "./$cli/🚦️verbs/📊️code-metric-verbs/📚️documents/🧪️tests/🟦️.ts"
}
check "$artifacts/$name/repo" > "$artifacts/$name-candidate.log" 2>&1
digest=$(shasum -a 256 "$artifacts/$name/repo" | cut -d' ' -f1)
SEMIO_BUILD_MODE=release SEMIO_WORKSPACE_ROOT="$root" SEMIO_LANGUAGE=en "$repo" --repo "$root" tools exec --light bun -- "$ticket/activate-native-release.ts" "$root" "$artifacts/$name/repo" "$digest" > "$artifacts/$name-install.log" 2>&1
check "$repo" > "$artifacts/$name-installed.log" 2>&1
tail -4 "$artifacts/$name-installed.log"
