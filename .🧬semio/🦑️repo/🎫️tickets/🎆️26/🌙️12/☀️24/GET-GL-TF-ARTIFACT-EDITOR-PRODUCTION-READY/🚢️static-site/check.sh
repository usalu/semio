#!/bin/zsh
# 🔎️ Scans a staged site, serves it without any special header like GitHub Pages and visits it in Chromium.
# usage: check.sh <site-folder> [<out-folder>]   CHECK_WALK=0 runs no browser
here=${0:A:h}; live=$here; while [[ ! -e $live/.git ]]; do live=${live:h}; done
if [[ -z ${SEMIO_SITE_GRANT:-} ]]; then cd $live; exec env SEMIO_SITE_GRANT=1 SEMIO_LANGUAGE=${SEMIO_LANGUAGE:-en} repo capacity run --memory=1536 -- zsh ${0:A} "$@"; fi
(( $# )) || { print -u2 "usage: check.sh <site-folder> [<out-folder>]"; exit 2 }
folder=${1:A}; out=${2:-$here/../🗑️generated/site}; mkdir -p $out
peer="$live/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🚢️static-site"
failed=0
node $here/scan.mjs $folder || failed=1
if [[ ${CHECK_WALK:-1} == 1 ]]; then
  port_file=$out/serve.port; rm -f $port_file
  node $peer/serve.mjs $folder $port_file > $out/serve.log 2>&1 &
  server=$!
  trap 'kill $server 2>/dev/null' EXIT INT TERM
  for attempt in {1..100}; do [[ -s $port_file ]] && break; sleep 0.2; done
  [[ -s $port_file ]] || { print -u2 "the static server did not start, see $out/serve.log"; exit 1 }
  read -r port pid < $port_file
  export PLAYWRIGHT_BROWSERS_PATH="$live/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"
  node $here/visit.mjs "http://127.0.0.1:$port/" $out/visit ${=SEMIO_SITE_JOURNEYS:-all} || failed=1
fi
(( failed )) && print "[check] FAIL" || print "[check] pass"
exit $failed
