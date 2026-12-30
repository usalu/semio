#!/bin/sh
# 🌍️ Turns the linked note component into the static site: stage, activate, build. sh 🌍️site-from-wasm.sh [prototype|release]; ONLY_BUILD=1 rebuilds the TypeScript around the module that is already activated, for test sites only
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; profile="${1:-prototype}"; logs="$here/🗑️generated/site-logs"; mkdir -p "$logs"
cd "$here/../../../../../../.." || exit 1
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_PLUGIN=note SEMIO_RENDERER=react S_OS_PORT=6080 SEMIO_VITE_HMR=0 BUN_JSC_forceRAMSize=2000000000
step() {
  name="$1"; tool="$2"; shift 2; started=$(date +%s); echo "=== $name"
  repo tools exec --light "$tool" -- "$@" > "$logs/$name.log" 2>&1; code=$?
  grep -av '"stage":"running"\|still running\|waiting [0-9]*s' "$logs/$name.log" | tail -12 | cut -c1-500; echo "$name: exit $code after $(($(date +%s) - started)) s"
  return "$code"
}
[ "${SKIP_STAGE:-}${ONLY_BUILD:-}" ] || step stage bun "$here/🐍️stage-note-component.ts" "$profile" || exit 1
if [ "${ONLY_BUILD:-}" = 1 ] && [ "$profile" != release ]; then echo "=== activation kept"; elif [ "$profile" = release ]; then step activate bun "$here/🐍️activate-note-native.ts" release; else step activate bun "$here/🐍️activate-note-native.ts"; fi || exit 1
step build node --max-old-space-size=2700 --experimental-transform-types "$here/🐍️build-note-site.ts" build "$profile" || exit 1
[ "$profile" = release ] && site=site || site=site-prototype
du -sh "$here/🗑️generated/$site"
