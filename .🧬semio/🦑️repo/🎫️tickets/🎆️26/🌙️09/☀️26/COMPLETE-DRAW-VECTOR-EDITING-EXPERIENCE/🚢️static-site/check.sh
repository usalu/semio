#!/bin/zsh
# usage: check.sh <folder> [journey-id…|all]  — scans a built site, serves it like GitHub Pages, visits it (no failed request, no other host, no error) and walks it in en and de. CHECK_WALK=0 runs no browser.
here="${0:A:h}"
kit="$here/../🚶️walk-kit"
repo_root="${here:h:h:h:h:h:h:h:h}"
(( $# )) || { print -u2 "usage: check.sh <folder> [journey-id…|all]"; exit 2 }
folder="${1:A}"; shift
[[ -d $folder ]] || { print -u2 "not a folder: $folder"; exit 2 }
out="${CHECK_OUT:-$here/../🗑️generated/static-site}"
mkdir -p "$out"
cd "$repo_root"
failed=0
repo "$here/scan.mjs" "$folder" || failed=1
node "$here/licences.mjs" "$folder" "${CHECK_PACKAGES:-$folder.packages.json}" || failed=1

port_file="$out/serve.port"
rm -f "$port_file"
repo capacity run --memory=160 -- node "$here/serve.mjs" "$folder" "$port_file" > "$out/serve.log" 2>&1 &
launcher=$!
server=
stop() {
  [[ -n $server ]] && kill $server 2>/dev/null
  kill $launcher 2>/dev/null
  wait $launcher 2>/dev/null
  rm -f "$port_file"
}
trap stop EXIT
trap 'exit 130' INT TERM
for attempt in {1..1500}; do [[ -s $port_file ]] && break; sleep 0.2; done
[[ -s $port_file ]] || { print -u2 "the static server did not start, see $out/serve.log"; exit 1 }
read -r port server < "$port_file"
origin="http://127.0.0.1:$port/"
code=$(curl -s -o /dev/null -w '%{http_code}' --max-time 10 "$origin")
[[ $code == 200 ]] || { print "[serve] FAIL entry answers $code"; failed=1 }
code=$(curl -s -o /dev/null -w '%{http_code}' --max-time 10 "${origin}missing-page")
[[ $code == 404 ]] || { print "[serve] FAIL missing page answers $code"; failed=1 }

repo "$here/verify.mjs" "$origin" || failed=1
encoded_port_file="$out/serve-encoded.port"
rm -f "$encoded_port_file"
repo capacity run --memory=160 -- node "$here/serve.mjs" "$folder" "$encoded_port_file" --encode > "$out/serve-encoded.log" 2>&1 &
encoded_launcher=$!
for attempt in {1..1500}; do [[ -s $encoded_port_file ]] && break; sleep 0.2; done
if [[ -s $encoded_port_file ]]; then
  read -r encoded_port encoded_server < "$encoded_port_file"
  repo "$here/verify.mjs" "http://127.0.0.1:$encoded_port/" || failed=1
  kill $encoded_server 2>/dev/null
else
  print "[serve] FAIL the content-encoding server did not start"; failed=1
fi
kill $encoded_launcher 2>/dev/null
wait $encoded_launcher 2>/dev/null
rm -f "$encoded_port_file"

if [[ ${CHECK_WALK:-1} == 1 ]]; then
  (( $# )) || set -- reload-keeps-the-drawing
  only=()
  [[ $1 == all ]] || only=(--journey ${(j:,:)@})
  export PLAYWRIGHT_BROWSERS_PATH="$repo_root/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" SEMIO_LANGUAGE=en
  repo "$here/visit.mjs" "$origin" "$out/visit" first de offline stalled || failed=1
  repo "$here/panels.mjs" "$origin" "$out/panels" || failed=1
  if grep -q '"kind":"preview"' "$folder/semio-release.json"; then repo "$here/notice.mjs" "$origin" "$out/notice" || failed=1; fi
  repo "$kit/acceptance.mjs" --serve "$origin" --out "$out/walk" $only || failed=1
  print "[walk] table: $out/walk/✅️acceptance.md"
fi
(( failed )) && print "[check] FAIL" || print "[check] pass"
exit $failed
