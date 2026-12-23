#!/bin/sh
# 🖼️ Red then green, under one build lock: the imported-view receiving law in ~/.rb/rm with the previous metadata receiver and with the current one. Usage (repo root): sh <this file> [green]
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime"
receiver="$HOME/.rb/rm/$base/🎞️command/📥️custody/🛂️manifest/metadata.rs"
run() {
  SEMIO_UNIT_CACHE_REMOTE=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$T/🗑️generated/b\"" --config "build.build-dir=\"$T/🗑️generated/b\"" test --manifest-path "$HOME/.rb/rm/$base/🧰️ops/📦️packages/🦀️rust/Cargo.toml" -p semio-plugin-runtime-ops --features original-actor-context-testing --test original-surface-view-read -- "$@"
}
G="$T/🗑️generated"
cp "$receiver" "$G/metadata.rm-before-resume.rs"; cp "$(dirname "$receiver")/🦀️.rs" "$G/manifest.rm-before-resume.rs"
python3 -I "$T/🐍️metadata-admit-resume.py" "$HOME/.rb/rm" "$PWD/$G/metadata.before.rs" || exit 1
python3 -I "$T/🐍️metadata-phase-adaptive.py" "$HOME/.rb/rm" && python3 -I "$T/🐍️restore-pack-ordinal.py" "$HOME/.rb/rm" || exit 1
if [ "$1" != green ]; then
  cp "$receiver" "$T/🗑️generated/metadata.after.rs"
  trap 'cp "$T/🗑️generated/metadata.after.rs" "$receiver"' EXIT INT TERM
  cp "$T/🗑️generated/metadata.before.rs" "$receiver"
  echo "== before"; run original_manifest_metadata > "$T/🗑️generated/metadata-red.log" 2>&1; echo exit $?
  cp "$T/🗑️generated/metadata.after.rs" "$receiver"; touch "$receiver"; trap - EXIT INT TERM
fi
echo "== after"; run original_manifest_metadata > "$T/🗑️generated/metadata-green.log" 2>&1; echo exit $?
if grep -q "could not compile" "$G/metadata-green.log"; then cp "$G/metadata.rm-before-resume.rs" "$receiver"; cp "$G/manifest.rm-before-resume.rs" "$(dirname "$receiver")/🦀️.rs"; echo restored rm; fi
grep -E "^error|^test |panicked|test result|stalled|refused" "$T/🗑️generated"/metadata-*.log | cut -c1-600 | head -60
