#!/bin/bash
# 🚀️ Proof-of-concept site outside the regular builder: `build.sh <variant> <out-name> <pluginId>=<moduleDir>...` (output: <ticket>/🗑️generated/poc-host/<out-name>).
set -eu
scripts="$(cd "$(dirname "$0")" && pwd)"; ticket="$(dirname "$scripts")"; live="$(cd "$ticket/../../../../../../.." && pwd -P)"
host="$ticket/🗑️generated/poc-host"; clone="$(cat "$host/clone-path")"; poc="$clone/poc"  # short path: source checks refuse paths over 256 characters
trial="$ticket/../../☀️20/GET-PROCEDURAL-WORKING-END-TO-END/🗑️generated/site-trial-release"
command -v bun >/dev/null || PATH="$(dirname "$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"):$PATH"
variant="$1"; name="$2"; shift 2
case "$name" in
  (*[!A-Za-z0-9._-]*|.*|"") echo "Use a fresh proof output directory name"; exit 1;;
esac
out="$host/$name"
mkdir "$out" || { echo "Proof output already exists or could not be created: $out"; exit 1; }
if [ "$variant" = architect ]; then
  case "${POC_SOURCE_CAPTURE:-}" in
    (*[!0-9a-f]*|"") echo "POC_SOURCE_CAPTURE requires a retained source digest prefix"; exit 1;;
  esac
  [ "${#POC_SOURCE_CAPTURE}" -eq 12 ] || { echo "POC_SOURCE_CAPTURE requires a 12-character prefix"; exit 1; }
fi
[ "$(df -g "$host" | awk 'NR==2{print $4}')" -ge 10 ] || { echo "less than 10 GB free"; exit 1; }
mkdir -p "$poc/engines" "$poc/public"
cp "$scripts"/{catalog.ts,entry.ts,index.html,vite.config.ts,copy-modules.ts,bridge.ts} "$poc/"
for engine in framework_surface framework_editor framework_os_node_graph; do
  cp -c "$trial"/assets/$engine-*.js "$poc/engines/$engine.js"; cp -c "$trial"/assets/${engine}_bg-*.wasm "$poc/engines/"
done
cp "$live/✏️s/🧑‍💻dev/🎭️variants/🏛️architect/🌐️site/icon.svg" "$poc/public/icon.svg"
cd "$poc"
(cd "$clone" && bun poc/catalog.ts "$@")
POC_VARIANT="$variant" POC_OUT="$out" POC_LIVE="$live" bun "$clone/node_modules/vite/bin/vite.js" build --config "$poc/vite.config.ts" --configLoader native
mkdir -p "$out/🔌️plugin-modules"
cp -cR "$trial/renderer-modules" "$trial/🖼️assets" "$out/"
cp -cR "$trial/🔌️plugin-modules/🧵️shard" "$trial/🔌️plugin-modules/🪞️vendor" "$out/🔌️plugin-modules/"
raw=()
for row in "$@"; do
  folder="${row#*=}"
  if [ -f "$folder/.semio-artifact.json" ]; then raw+=("$row")
  elif ls "$folder"/*.wasm.gz.bin >/dev/null 2>&1; then
    kind="$(basename "$(dirname "$folder")")"; mkdir -p "$out/$kind"; cp -cR "$folder" "$out/$kind/"
  else echo "neither a staged nor a built module: $folder"; exit 1; fi
done
[ ${#raw[@]} -eq 0 ] || bun copy-modules.ts "$out" "${raw[@]}"
for row in ${raw[@]+"${raw[@]}"}; do bun bridge.ts "$out/🔌️plugin-modules/$(basename "${row#*=}")"; done  # the packaged host files come from the live tools of another app channel
find "$out/🔌️plugin-modules" "$out/🧩️extension-modules" \( -name '*.d.ts' -o -name '🧾️sources.json' -o -name '🧾️transpile.json' \) -type f -delete 2>/dev/null || true
cp -c "$trial/🧾️packed.json" "$out/"
printf 'programming.semio-tech.com\n' > "$out/CNAME"; : > "$out/.nojekyll"; cp "$out/index.html" "$out/404.html"
cat > "$out/PROOF.md" <<'NOTE'
Proof of concept / Machbarkeitsnachweis. Not a release / Keine Veröffentlichungsfassung.

- App channel 27.
- Host patches 01-06, 08-30, 40-43, 45-49, 51-54 and 56 of the Procedural ticket, shell-patches/01 of this ticket, and the empty palette hint adjustment.
- Engines (Surface, Editor, NodeGraph), shard worker, preview2 shim, fonts and renderer assets reused from the site-trial-release build of capture f58975f9e9af.
- Module host files (bridge.js, host shim) rendered with the capture's own generators, because the packaged ones belong to app channel 28.
- Built outside the regular builder; the regular builder and its receipt check were not used.
NOTE
if [ "$variant" = architect ]; then
  printf '\n- Architect sources from retained capture %s.\n' "$POC_SOURCE_CAPTURE" >> "$out/PROOF.md"
fi
[ "$variant" = architect ] || printf '\nDry run with variant %s, not Architect / Testlauf, nicht Architect.\n' "$variant" >> "$out/PROOF.md"
python3 -I "$scripts/check.py" "$out"
