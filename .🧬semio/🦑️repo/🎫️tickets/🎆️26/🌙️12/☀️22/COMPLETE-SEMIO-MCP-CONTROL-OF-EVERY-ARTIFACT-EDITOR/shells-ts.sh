#!/bin/bash
# 🧪️ The shell and MCP TypeScript suites through the repository's own runner, one small part at a time: bash shells-ts.sh <part …>; parts: bridge guard state route runtime mcp host
# SHELLS_COPY=1 runs them in the coherent source copy, without `repo`.
# Each part writes 🗑️generated/shells/ts-<part>.{log,exit}. AgentBridge files only run under Vitest with the two suite switches.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; L="$T/🗑️generated/shells"; mkdir -p "$L"; export SEMIO_LANGUAGE=en
OS="🧰️framework/🛍️products/💻️os/🔨️modules"; E="$OS/📺️renderer/🧑‍🎨engine/🧱️elements"; H="$E/🏛️ShellHost"; X="$OS/📺️renderer/🧑‍🎨engine/🧪️tests"
for part in "$@"; do
  unset SEMIO_INCLUDE_AGENT_BRIDGE SEMIO_TEST_LEVEL; files=()
  case "$part" in
    bridge) export SEMIO_INCLUDE_AGENT_BRIDGE=1 SEMIO_TEST_LEVEL=long; for n in 🔭️config-discovery 🧬️frame-codec 🛠️tool-call-lifecycle 🚏️artifact-routes 🤝️handshake-ladder; do files+=("$E/🔗️AgentBridge/🧪️tests/$n/🟦️.ts"); done;;
    guard) files=("$H/🚧️agent-replacement-guard/🧪️tests/🟦️.test.ts" "$H/🚧️agent-replacement-guard/🧪️tests/🎯️end-to-end.test.ts");;
    state) files=("$H/🪞️agent-shell-state/🧪️tests/🟦️.test.ts" "$H/🪞️agent-shell-state/🧪️tests/🎯️chrome.test.ts" "$H/🪞️agent-shell-state/🧪️tests/🪝️port.test.ts" "$H/🗨️agent-dialog-open/🧪️tests/🟦️.test.ts");;
    route) files=("$H/🌉️agent-artifact-route/🧪️tests/🟦️.test.ts" "$H/🪪️hub-actor/🧪️tests/🟦️.test.ts");;
    runtime) export SEMIO_TEST_LEVEL=long; files=("$X/🛰️framework-plugin-runtime/🟦️.ts" "$X/🔌️plugin-runtime-suite/🟦️.tsx");;
    mcp) while IFS= read -r f; do files+=("$f"); done < <(find "$OS/🌉️mcp/🧪️tests" -mindepth 2 -maxdepth 2 -name '🟦️.ts' -not -path '*🎚️config*' | sort);;
    host) while IFS= read -r f; do files+=("$f"); done < <(find "$H" \( -name '*.test.ts' -o -name '*.test.tsx' \) -not -path '*agent-replacement-guard*' -not -path '*agent-shell-state*' -not -path '*agent-dialog-open*' -not -path '*agent-artifact-route*' -not -path '*hub-actor*' | sort);;
  esac
  rm -f "$L/ts-$part.exit"
  if [ -z "$SHELLS_COPY" ]; then repo test-file --json -- "${files[@]}" > "$L/ts-$part.log" 2>&1; echo $? > "$L/ts-$part.exit"
  else
    vitest=(); bunt=(); for f in "${files[@]}"; do [ -f ".cache/native-mcp/src/$f" ] || { echo "missing in the copy: $f"; continue; }; if grep -q "from \"bun:test\"" ".cache/native-mcp/src/$f"; then bunt+=("./$f"); else vitest+=("$PWD/.cache/native-mcp/src/$f"); fi; done
    code=0; : > "$L/ts-$part.log"
    [ ${#vitest[@]} -eq 0 ] || bash "$T/copy-vitest.sh" "${vitest[@]}" >> "$L/ts-$part.log" 2>&1 || code=1
    [ ${#bunt[@]} -eq 0 ] || (cd .cache/native-mcp/src && "$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)" test --timeout 300000 "${bunt[@]}") >> "$L/ts-$part.log" 2>&1 || code=1
    echo $code > "$L/ts-$part.exit"
  fi
  echo "$part: ${#files[@]} files, exit $(cat "$L/ts-$part.exit")"
done
