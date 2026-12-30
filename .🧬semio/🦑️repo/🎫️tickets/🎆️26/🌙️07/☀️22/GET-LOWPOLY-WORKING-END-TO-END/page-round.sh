#!/bin/zsh
# 🔁️ Builds the site from the page copy ~/.lp/page and runs browser journeys on it. Usage: page-round.sh <run-id> <en|de> <journeys|all>   Env: WASM=<component> (default ~/.lp/good-feat), TIMEOUT=90, SITE=<folder> (default ~/.lp/sites/<run-id>), REUSE=1 (do not build)
here=${0:A:h}; site=${SITE:-$HOME/.lp/sites/$1}; mkdir -p "$HOME/.lp/sites"
if [ -z "${REUSE:-}" ]; then
  touch "$HOME/.lp/hold"; STAGE=$HOME/.lp/page zsh "$here/stage-site.sh" "${WASM:-$HOME/.lp/good-feat/semio_hub_lowpoly_component.wasm}" "$site" 2>&1 | grep -E 'failed|Published|problems|no file|withheld lowpoly' | cut -c1-400; rm -f "$HOME/.lp/hold"
fi
[ -f "$site/index.html" ] && TIMEOUT=${TIMEOUT:-90} "$here/stage-journeys.sh" "$1" "$site" "$2" "$3" | grep -E 'PASS|FAIL|passed|median' | cut -c1-420
