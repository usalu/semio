#!/bin/sh
# 🚢️ From a linked slim component to a served, first-tested site: ship-slim.sh [first test stages, default "1 2"]; waits for a running pdf-slim build, then stages, builds, serves on 6262 and tests.
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; cd "$T/../../../../../../.." || exit 1
P=semio-hub-stdio-pdf-1-7-editor-prototype-component; G="$T/🗑️generated"; capture="$G/wasm-pdf/$P.json"
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY="$HOME/Library/Caches/semio/state/3f08bbea" SEMIO_LANGUAGE=en SEMIO_DESCRIPTOR_SOURCE=module
while [ "$(cat "$G/cargo/lock/name" 2>/dev/null)" = pdf-slim ]; do sleep 5; done
tail -1 "$G/cargo/pdf-slim.log" | cut -c1-200
[ -f "${capture%.json}.wasm" ] && [ -z "$(find "${capture%.json}.wasm" -mmin +15)" ] || { echo "NO NEW WASM"; exit 1; }
ls -l "${capture%.json}.wasm" | awk '{print "wasm MB", $5/1048576}'; gzip -6 -c "${capture%.json}.wasm" | wc -c | awk '{print "gzip MB", $1/1048576}'
date; repo tools exec --light bun -- "$T/stage-component.ts" stage "$P" "$capture" > "$G/stage.log" 2>&1 || { echo "STAGE FAILED"; grep -av '"stage"' "$G/stage.log" | tail -12 | cut -c1-400; exit 2; }
date; repo capacity run --memory=3072 -- repo tools exec --light bun -- "$T/build-pdf-site.ts" build prototype > "$G/site-build.log" 2>&1 || { echo "SITE FAILED"; grep -av '"stage"' "$G/site-build.log" | tail -14 | cut -c1-400; exit 3; }
grep -a '^site\|MB\|built' "$G/site-build.log" | tail -5 | cut -c1-240
for old in $(lsof -tiTCP:6262 -sTCP:LISTEN); do kill "$old"; done
(cd "$G/site" && nohup python3 -m http.server 6262 --bind 127.0.0.1 >/dev/null 2>&1 &); sleep 2
curl -s -o /dev/null -w 'served %{http_code}\n' http://127.0.0.1:6262/ || exit 4
for stage in ${1:-1 2}; do sh "$T/run-new.sh" new "$stage" 2>&1 | tail -16 | cut -c1-260; done; date
