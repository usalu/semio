#!/bin/sh
# 🚪️ Copies framework files from the live tree into the frozen build copy and keeps them only if the remodel editor still compiles; otherwise every file is put back.
# Usage (repo root): sh <this file> <file> [<file> …]   (paths relative to the repo root; exit 0 = kept)
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { mkdir -p "$ticket/🗑️generated"; SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$ticket/🗑️generated/build.lock" sh "$0" "$@"; }
[ $# -gt 0 ] || { echo "offer-framework: no files" >&2; exit 2; }
for file in "$@"; do [ -f "$file" ] || { echo "offer-framework: missing in live: $file" >&2; exit 2; }; done
. "$ticket/🐍️frozen-framework.sh"
backup=$(mktemp -d "$PWD/$ticket/🗑️generated/offer.XXXXXX") || exit 3
restore() {
  for file in "$@"; do
    if [ -f "$backup/$file" ]; then cp "$backup/$file" "$frozen/$file"; else rm -f "$frozen/$file"; fi
    [ ! -f "$frozen/$file" ] || touch "$frozen/$file"
  done
  rm -rf "$backup"
}
for file in "$@"; do
  mkdir -p "$frozen/$(dirname "$file")" "$backup/$(dirname "$file")"
  [ ! -f "$frozen/$file" ] || cp "$frozen/$file" "$backup/$file"
done
trap 'restore "$@"; exit 130' INT TERM HUP
for file in "$@"; do cp "$file" "$frozen/$file"; touch "$frozen/$file"; done
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off sh "$ticket/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" -p semio-s-artifact-remodel-remodeling --test editor --no-run
status=$?
if [ "$status" = 0 ]; then rm -rf "$backup"; echo "offer-framework: kept $# file(s)"; else restore "$@"; echo "offer-framework: not compiling, $# file(s) put back"; fi
exit "$status"
