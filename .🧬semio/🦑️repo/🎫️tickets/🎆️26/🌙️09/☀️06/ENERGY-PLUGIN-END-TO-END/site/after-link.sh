#!/bin/sh
# usage: after-link.sh [finish|bundle|export|accept ...] — from the linked component to the accepted site folder; without arguments all four in this order.
# finish: descriptor pair and hashes into ~/.frz/energy-component-energy1; bundle: interface from ~/.frz/energy-site/src; export: a new folder
# ~/.frz/energy-site/export-N and a second one that keeps the first one's files; accept: first visits, the suite on the served export, the upgrade.
set -e
here=$(cd "$(dirname "$0")" && pwd); ticket=$(dirname "$here"); live=${here%/.🧬semio/*}; bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
tree=${ENERGY_TREE:-$HOME/.l/3f08/c/1c86af7c4750}; wasm=${ENERGY_WASM:-$HOME/.frz/energy-link/out/semio_hub_energy_component.wasm}
built=${ENERGY_BUILT:-$HOME/.frz/energy-component-energy1}; site=$HOME/.frz/energy-site; src=$site/src; generated=$ticket/🗑️generated; modules=$src/.cache/b/p/m/browser/prototype/modules
export SEMIO_LANGUAGE=en SEMIO_FLEET_FETCH=off; cd "$live"; mkdir -p "$generated"
admitted() { memory=$1; shift; repo capacity run --memory="$memory" -- "$@"; }
step() { echo "[after-link] $(date +%T) $*"; }
# ENERGY_MEMORY=spare asks a little less than the gate's current spare instead of the step's own figure (on a machine whose other programs hold the rest).
ask() {
  [ "${ENERGY_MEMORY:-}" = spare ] || { echo "${ENERGY_MEMORY:-$1}"; return; }
  spare=$(repo capacity status 2>/dev/null | sed -n 's/.*, \(-\{0,1\}[0-9]*\) MB spare.*/\1/p' | head -1)
  got=$((${spare:-0} - 100)); [ "$got" -lt "$1" ] || got=$1; [ "$got" -ge 512 ] || got=512; echo "$got"
}
for stage in ${@:-finish bundle export accept}; do
  case $stage in
  finish)
    step "describe and hash $wasm"
    admitted 2048 "$bun" "$here/finish-component.ts" "$wasm" "$built" ;;
  bundle)
    step "materialize into $src"
    sed -n 's/^export const APP_CHANNEL_VERSION = \([0-9]*\);.*/[after-link] interface app channel \1/p' "$src/🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts"
    [ ! -e "$modules/🏬️bim" ] || { chmod -R u+w "$modules/🏬️bim"; rm -rf "$modules/🏬️bim"; }
    admitted "$(ask 3072)" sh -c 'cd "$1" && shift && exec "$@"' sh "$src" "$bun" "$here/module.mjs" "$src" "$built" "$tree"
    admitted 512 "$bun" "$here/descriptor-check.mjs" "$src" "$modules/🔋️energy"
    python3 -I "$live/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/guest-recovery-1223/materialized.py" "$src"
    admitted 512 "$bun" --smol "$here/stage-assets.mjs" "$src"
    admitted 512 "$bun" "$here/session.mjs" "$src"
    step "bundle"
    [ ! -e "$site/dist" ] || { chmod -R u+w "$site/dist"; rm -rf "$site/dist"; }
    admitted "$(ask 4096)" "$bun" "$here/bundle.mjs" "$src" "$site/dist" >"$generated/bundle.log" 2>&1 || { grep -aiE 'error' "$generated/bundle.log" | cut -c1-600 | head -20; exit 1; }
    grep -aE '\[site\]|built in' "$generated/bundle.log" | cut -c1-300 ;;
  export)
    base=${ENERGY_EXPORT:-$site/export}; n=1; while [ -e "$base-$n" ]; do n=$((n + 1)); done; first=$base-$n second=$base-$((n + 1))
    exporter="$live/🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/📜️script.ts"
    step "export $first and $second"
    SEMIO_SITE_SOURCE=$src admitted 1024 "$bun" "$exporter" export energy "$first" --from "$site/dist" --descriptor "$built"
    SEMIO_SITE_SOURCE=$src admitted 1024 "$bun" "$exporter" export energy "$second" --from "$site/dist" --descriptor "$built" --previous "$first"
    printf '%s\n%s\n' "$first" "$second" >"$site/exports" ;;
  accept)
    first=$(sed -n 1p "$site/exports"); second=$(sed -n 2p "$site/exports")
    exporter="$live/🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/📜️script.ts"
    step "first visits of $first"
    admitted "$(ask 3072)" "$bun" "$ticket/acceptance/first-visit.ts" "$first" "$generated/first-visit" || echo "[after-link] first visits failed"
    step "suite on the served $first"
    admitted "$(ask 3072)" "$bun" "$exporter" check "$first" -- "$bun" "$ticket/acceptance/run.ts" 72-authoring 78-draw 50-exchange 40-run 80-results 30-edit 84-german 08-single 09-site || echo "[after-link] suite not green"
    step "upgrade from $first to $second"
    admitted "$(ask 3072)" "$bun" "$ticket/acceptance/upgrade.ts" "$first" "$second" "$generated/upgrade" || echo "[after-link] upgrade failed" ;;
  *) echo "unknown stage $stage" >&2; exit 2 ;;
  esac
  step "$stage done"
done
