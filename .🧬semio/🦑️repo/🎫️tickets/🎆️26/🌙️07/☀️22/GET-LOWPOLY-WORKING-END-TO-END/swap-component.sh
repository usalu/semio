#!/bin/zsh
# 🔄️ Publishes the last built component and swaps it into the finished bundle without running Vite, then publishes the site. For changes in Rust only. Usage: swap-component.sh [<destination>]   Env: GRANT_MB=1300
here=${0:A:h}; root=${here%%/.🧬semio/*}; cd "$root" || exit 2
if [ -z "${SWAP_INNER:-}" ]; then SEMIO_LANGUAGE=en SWAP_INNER=1 exec repo capacity run --memory=${GRANT_MB:-1300} -- zsh "$0" "$@"; fi
PUBLISH=1 FAST=1 PREPARE_ONLY=1 zsh "$here/lowpoly-serve.sh" 2>&1 | cut -c1-300 | tail -8; [ ${pipestatus[1]} -eq 0 ] || exit 3
/usr/bin/rsync -a --delete --exclude .semio-artifact.json "$HOME/.lp/src/.cache/b/p/m/browser/prototype/modules/💠️lowpoly/" "$HOME/.lp/bundle/🔌️plugin-modules/💠️lowpoly/" || exit 4
SKIP_BUNDLE=1 zsh "$here/lowpoly-site.sh" "$@"
