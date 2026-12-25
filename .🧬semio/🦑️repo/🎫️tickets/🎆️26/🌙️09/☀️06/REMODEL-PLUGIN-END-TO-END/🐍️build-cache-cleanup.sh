#!/bin/sh
# 🧹️ Builds the unit cache cleanup of the live tree as a small `repo` program for the ticket's builds (🦀️cache-cleanup), under the ticket build lock, checks it on two test stores and publishes its path in 🗑️generated/repo-binary.path once ~/.rb/pg also hands the store and the program to its collector (waits up to 25 minutes for that, without the lock). Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
if [ -z "$SEMIO_TICKET_BUILD_LOCKED" ]; then
  SEMIO_TICKET_BUILD_LOCKED=1 /usr/bin/lockf -k "$ticket/🗑️generated/build.lock" sh "$0" "$@" || exit $?
  launch="$HOME/.rb/pg/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts"; limit=$(($(date +%s) + 1500))
  until grep -q '"SEMIO_CAS_ROOT","SEMIO_REPO_BINARY"' "$launch"; do
    [ "$(date +%s)" -lt "$limit" ] || { echo "the collector patch is not in pg, path not published ($(date +%T))"; exit 7; }
    sleep 3
  done
  printf '%s\n' "$ticket/🗑️generated/repo-cleanup/repo" > "$ticket/🗑️generated/repo-binary.path.new" && mv "$ticket/🗑️generated/repo-binary.path.new" "$ticket/🗑️generated/repo-binary.path"
  echo "path published $(date +%T)"; exit 0
fi
started=$(date +%s); echo "lock taken $(date +%T)"
crate="$ticket/🦀️cache-cleanup"; target="$ticket/🗑️generated/cleanup-target"; place="$ticket/🗑️generated/repo-cleanup"
[ "$(df -g /System/Volumes/Data | awk 'NR==2{print $4}')" -ge 6 ] || { echo "disk below 6 GB"; exit 5; }
mkdir -p "$place"; cp Cargo.lock "$crate/Cargo.lock" || exit 3
CARGO_HOME="${CARGO_HOME:-/Volumes/SemioBuild/state/b/r/m/cargo/home}" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off SEMIO_UNIT_CACHE_REMOTE=off sh "$ticket/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config "build.target-dir=\"$target\"" --config "build.build-dir=\"$target\"" build --offline --manifest-path "$crate/Cargo.toml" || { echo "build failed after $(($(date +%s) - started)) s"; exit 1; }
cp "$target/debug/repo" "$place/repo.new" && chmod 755 "$place/repo.new" || exit 1
sh "$ticket/🧪️cleanup-check.sh" "$place/repo.new" || { echo "the check failed, nothing published"; exit 1; }
"$place/repo.new" --version | head -2
mv "$place/repo.new" "$place/repo"
echo "built and checked $place/repo after $(($(date +%s) - started)) s"
