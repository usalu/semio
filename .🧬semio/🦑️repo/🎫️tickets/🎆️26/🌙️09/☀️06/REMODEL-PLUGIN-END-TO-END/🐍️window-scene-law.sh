#!/bin/sh
# 🪟️ The window crate's scene resource laws in ~/.rb/rm with the trace room, under one build lock; lands the shared trace delta constant and restores it when it does not compile. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
export SEMIO_UNIT_CACHE_REMOTE=off
limits="$HOME/.rb/rm/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/⏱️limits-and-job-slot/🦀️.rs"
cp "$limits" "$T/🗑️generated/limits.before.rs"
python3 -I -c 'import sys; p = sys.argv[1]; s = open(p, encoding="utf-8").read(); open(p, "w", encoding="utf-8").write(s.replace("TOOL_RUN_TRACE_DELTA_BYTES: usize = 262_144;", "TOOL_RUN_TRACE_DELTA_BYTES: usize = semio_framework_tool_run::TOOL_RUN_TRACE_PAGE_BYTES_MAX;"))' "$limits"
log="$T/🗑️generated/window-scene.log"
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$T/🗑️generated/b\"" --config "build.build-dir=\"$T/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$HOME/.rb/rm/Cargo.toml" -p semio-plugin-window-transient --lib -- scene > "$log" 2>&1
echo "exit $?"
grep -E "^error|^test |panicked|test result|left:|right:" "$log" | cut -c1-300 | head -40
if grep -qE "^error|could not compile" "$log"; then cp "$T/🗑️generated/limits.before.rs" "$limits"; touch "$limits"; echo "limits restored"; fi
