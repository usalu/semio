#!/bin/bash
# 🦀️ One native cargo at a time for the DWG workspace, all lanes share its target folder. Usage: native-cargo.sh <cargo args>
set -u -o pipefail
ROOT="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"
TARGET=/private/tmp/dwg-target LOCK=/private/tmp/dwg-target.lock
mkdir -p "$TARGET"
until mkdir "$LOCK" 2>/dev/null; do kill -0 "$(cat "$LOCK/pid" 2>/dev/null)" 2>/dev/null || { sleep 2; kill -0 "$(cat "$LOCK/pid" 2>/dev/null)" 2>/dev/null || rm -rf "$LOCK"; }; sleep 2; done
echo $$ > "$LOCK/pid"; trap 'rm -rf "$LOCK"' EXIT
[ "$(df -g /private/tmp | awk 'END{print $4}')" -ge 12 ] || { echo "error: less than 12 GB free on disk"; exit 3; }
# The frozen framework copy: the live framework is half way through another team's interface change. Only the DWG artifact is live.
DWG="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg" SOURCE="${SOURCE:-/private/tmp/dwg-src}"
[ "$SOURCE" = "$ROOT" ] || rsync -a --checksum --delete "${DWG_FROM:-$ROOT/$DWG}/" "$SOURCE/$DWG/" || exit 2
cd "$ROOT" || exit 2
COMMAND="$1"; shift
CARGO_TARGET_DIR="$TARGET" CARGO_BUILD_BUILD_DIR="$TARGET/b" RUSTC="$(rustup which rustc)" CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS="${JOBS:-1}" CARGO_PROFILE_DEV_DEBUG=0 RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER= SEMIO_LANGUAGE=en repo capacity run --memory="${MEMORY:-700}" -- cargo "$COMMAND" --manifest-path "$SOURCE/$DWG/Cargo.toml" "$@"
