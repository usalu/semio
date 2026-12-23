#!/bin/sh
# 🧺️ One build slot for every waiting law: moved-cause log, burst (with a work probe when red), pack, ordinal, ledger. Each step restores ~/.rb/rm unless its law keeps the change. Usage (repo root), after "component build exit": sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
G="$T/🗑️generated"; J="🧰️framework/🔨️modules/🧵️job"
free() { df -g . | awk 'NR==2{print $4}'; }
[ "$(free)" -ge 6 ] || { echo "disk below floor: $(free) GB"; exit 2; }
job() { SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$G/b\"" --config "build.build-dir=\"$G/b\"" "$@"; }

echo "== moved-cause log"
backup="$G/moved-cause-backup"; mkdir -p "$backup"
cp "$HOME/.rb/rm/$J/🏭️construction/🦀️.rs" "$backup/1"; cp "$HOME/.rb/rm/$J/🏭️construction/🧪️tests/🦀️.rs" "$backup/2"
cp "$J/🏭️construction/🦀️.rs" "$HOME/.rb/rm/$J/🏭️construction/🦀️.rs"; cp "$J/🏭️construction/🧪️tests/🦀️.rs" "$HOME/.rb/rm/$J/🏭️construction/🧪️tests/🦀️.rs"
if job test --manifest-path "$HOME/.rb/rm/$J/📦️packages/🦀️rust/Cargo.toml" -p semio-framework-job --features testkit --lib > "$G/moved-cause.log" 2>&1; then echo "moved-cause green, kept"; else echo "moved-cause red, restored"; cp "$backup/1" "$HOME/.rb/rm/$J/🏭️construction/🦀️.rs"; cp "$backup/2" "$HOME/.rb/rm/$J/🏭️construction/🧪️tests/🦀️.rs"; fi
grep -a "^error\|panicked at\|^test result\|FAILED" "$G/moved-cause.log" | cut -c1-400 | head

echo "== burst"
sh "$T/🐍️burst-law.sh" > "$G/burst-step.log" 2>&1; cat "$G/burst-step.log" | cut -c1-600
if grep -a -q "test original_manifest_metadata_survives_a_burst_under_shrunken_turns ... FAILED" "$G/burst.log" && [ "$(free)" -ge 6 ]; then
  echo "== burst work probe"
  budget="$J/📬️outcome/🪙️budget/🦀️.rs"; cp "$HOME/.rb/rm/$budget" "$backup/3"
  python3 -I "$T/🐍️burst-probe.py" "$HOME/.rb/rm" && sh "$T/🐍️burst-law.sh" > "$G/burst-probe-step.log" 2>&1
  cp "$backup/3" "$HOME/.rb/rm/$budget"; echo "probe removed"
  grep -a -m1 -A60 "^WORKPROBE" "$G/burst.log" | cut -c1-300
fi

for law in pack-law ordinal-law decoder-ownership-fix; do
  [ "$(free)" -ge 6 ] || { echo "disk below floor before $law"; exit 2; }
  echo "== $law"; sh "$T/🐍️$law.sh" 2>&1 | cut -c1-600
done
