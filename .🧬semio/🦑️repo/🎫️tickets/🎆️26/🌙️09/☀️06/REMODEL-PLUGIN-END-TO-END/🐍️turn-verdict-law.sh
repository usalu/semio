#!/bin/sh
# 🚧️ The turn-verdict law and a check of the containing plugin crates in ~/.rb/rm under one build lock; lands the change in rm and restores rm when it does not compile. Usage (repo root): sh <this file> <contain.py> <package>...
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
export SEMIO_UNIT_CACHE_REMOTE=off
apply="$1"; shift
G="$T/🗑️generated/turn-verdict"
mkdir -p "$G/before"
P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
files="🧰️framework/🔨️modules/⏯️tool-run/🦀️.rs
🧰️framework/🔨️modules/⏯️tool-run/📦️packages/🦀️rust/🦀️.rs
🧰️framework/🔨️modules/⏯️tool-run/🏷️actions-labels/🦀️.rs
🧰️framework/🔨️modules/🧵️job/🦀️.rs
$P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs
$P/⏯️tool-run/🧵️instance/👀️generation-watch-and-turn-driver/🦀️.rs
$P/⏯️tool-run/🧵️instance/🎟️job-admission-and-finalize-turn/🦀️.rs
$P/🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs
$P/🏛️ownership/⚠️failure/🦀️.rs"
n=0; echo "$files" | while IFS= read -r f; do n=$((n+1)); cp "$HOME/.rb/rm/$f" "$G/before/$n"; done
restore() { n=0; echo "$files" | while IFS= read -r f; do n=$((n+1)); cp "$G/before/$n" "$HOME/.rb/rm/$f"; touch "$HOME/.rb/rm/$f"; done; echo "rm restored"; }
V="🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict"
for part in . 🧫️fixtures 🧪️tests; do mkdir -p "$HOME/.rb/rm/$V/$part"; cp "$V/$part/"*.* "$HOME/.rb/rm/$V/$part/"; done
python3 -I "$apply" "$HOME/.rb/rm" || { restore; exit 1; }
run() {
  CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$T/🗑️generated/b\"" --config "build.build-dir=\"$T/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' "$@"
}
run test --manifest-path "$HOME/.rb/rm/🧰️framework/🔨️modules/🧵️job/📦️packages/🦀️rust/Cargo.toml" -p semio-framework-job --lib -- turn_refusal > "$G/law.log" 2>&1
echo "law exit $?"
pkgs=""; for p in "$@"; do pkgs="$pkgs -p $p"; done
run check -Z feature-unification --manifest-path "$HOME/.rb/rm/Cargo.toml" $pkgs > "$G/check.log" 2>&1
status=$?
echo "check exit $status"
grep -E -A8 "^error|^test |panicked|test result" "$G/law.log" "$G/check.log" | cut -c1-300 | head -60
if grep -qE "^error|could not compile" "$G/law.log" "$G/check.log" || [ "$status" != 0 ]; then restore; fi
