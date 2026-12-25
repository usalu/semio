#!/bin/sh
# 🚀️ One turn on the build lock: refreshes ~/.rb/rm from the remodel base, checks the native remodel crate, recuts ~/.rb/pg with the runtime fixes, link-checks the shell files and builds the release component. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
generated="$ticket/🗑️generated"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/caffeinate -i /usr/bin/lockf -k "$generated/remodel-turn.lock" /usr/bin/lockf -k "$generated/build.lock" sh "$0" "$@"
export LC_ALL=en_US.UTF-8
out="$generated/playground"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
echo "lock taken $(date +%T)"
. "$ticket/🐍️frozen-framework.sh"
manifest="$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml"
cargo update --workspace --offline --quiet --manifest-path "$manifest" || exit 3
CARGO_BUILD_JOBS=2 SEMIO_REPO_SELF_REINSTALL=off SEMIO_UNIT_CACHE_REMOTE=off sh "$ticket/🐍️granted.sh" 1500 sh "$ticket/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$generated/b\"" --config "build.build-dir=\"$generated/b\"" --config 'resolver.feature-unification="workspace"' check -Z feature-unification --manifest-path "$manifest" -p semio-s-artifact-remodel-remodeling --lib > "$out/recut-check.log" 2>&1
status=$?
echo "native check exit $status $(date +%T)"
[ "$status" = 0 ] || { grep -A6 '^error' "$out/recut-check.log" | head -40; exit "$status"; }
python3 -I "$ticket/🐍️recut.py" --apply --containment --list > "$out/recut-apply.log" 2>&1 || { tail -5 "$out/recut-apply.log"; exit 4; }
for fix in command-stall-rm decoder-ownership-fix no-progress-pg; do python3 -I "$ticket/🐍️$fix.py" "$HOME/.rb/pg" || { echo "$fix failed"; exit 5; }; done
tail -3 "$out/recut-apply.log"
(cd "$HOME/.rb/pg" && for file in ./📜️script.ts "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🟦️.ts" "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts"; do [ -f "$file" ] || continue; "$bun" build "$file" --target=bun --packages=external --outdir "$generated/link-check" 2>&1 | grep -A3 '^error' && exit 1; done; exit 0) || { echo "link check failed"; exit 6; }
echo "recut and link check done $(date +%T)"
SEMIO_PLAYGROUND_REFRESH=off SEMIO_PLAYGROUND_COPY="$HOME/.rb/pg" sh "$ticket/🐍️playground-component.sh"
status=$?
echo "component exit $status $(date +%T)"
exit "$status"
