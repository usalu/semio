#!/bin/sh
# 🚀️ One hold of the ticket build lock: brings the live remodel and JPEG sources into ~/.rb/rm, checks the native remodel
# crate there, recuts ~/.rb/pg and builds the release component from it. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$ticket/🗑️generated/build.lock" sh "$0" "$@"
export LC_ALL=en_US.UTF-8
out="$ticket/🗑️generated/playground"
mkdir -p "$out"
echo "lock taken $(date +%T)"
[ "$(df -g /System/Volumes/Data | awk 'NR==2{print $4}')" -ge 14 ] || { rm -rf "$ticket/🗑️generated/b/debug"; echo "deleted the test target for disk room: $(df -g /System/Volumes/Data | awk 'NR==2{print $4}') GB free"; }
. "$ticket/🐍️frozen-framework.sh"
if [ -d "$HOME/.rb/cut-remodel" ]; then /usr/bin/rsync -a --checksum --delete "$HOME/.rb/cut-remodel/" "$frozen/✏️s/🔌️plugins/📸️remodel/" || exit 3; echo "remodel sources: the compiled snapshot ~/.rb/cut-remodel"; fi
CARGO_BUILD_JOBS=3 SEMIO_REPO_SELF_REINSTALL=off SEMIO_UNIT_CACHE_REMOTE=off sh "$ticket/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' check -Z feature-unification --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" -p semio-s-artifact-remodel-remodeling --lib > "$out/recut-check.log" 2>&1
status=$?
echo "native check exit $status $(date +%T)"
[ "$status" = 0 ] || exit "$status"
python3 -I "$ticket/🐍️recut.py" --apply --containment --list > "$out/recut-apply.log" 2>&1 || { echo "recut failed"; exit 4; }
echo "recut applied $(date +%T)"
until grep -qs "build os-hub" "$ticket/🗑️generated/acceptance-stage1.log" || [ "$(date +%H%M)" -ge 1755 ]; do sleep 10; done
echo "component cargo starts $(date +%T)"
SEMIO_PLAYGROUND_REFRESH=off SEMIO_PLAYGROUND_COPY="$HOME/.rb/pg" sh "$ticket/🐍️playground-component.sh"
