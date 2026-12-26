#!/bin/sh
# ⚖️ Old against new gateway on the same documents, one live run at a time: genesis, the same stored document, a damaged one and a cancelled print.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; N="$PWD/.cache/native-mcp"; G="$T/🗑️generated/measure/compare"; mkdir -p "$G"
OLD="$N/kept-models/gateway-set2-succession"; NEW="$N/gateway-final-trace"; CATALOG="$N/sets/2/catalog"
run() { out="$G/$1"; shift; echo "== $(basename "$out") $(date +%T)"; timeout 1500 node "$T/codec-compare.mjs" "$out" "$@" 2>&1 | tail -12; }
same() { if cmp -s "$G/$1/answers.json" "$G/$2/answers.json"; then echo "EQUAL $1 $2"; else echo "DIFFERENT $1 $2"; diff "$G/$1/answers.json" "$G/$2/answers.json" | head -12 | cut -c1-300; fi; }
for kind in ${@:-note draw en1990}; do
  case $kind in
    note) models="$N/sets/2/note/location.local-test.json"; app='s.note.note@1/*#editor';;
    draw) models="$N/local-models/draw/location.local-test.json"; app='s.draw.drawing@1/*#editor';;
    en1990) models="$N/local-models/norm-eurocode/location.local-test.json"; app='s.norm-eurocode.en1990@1/*#editor';;
  esac
  [ $kind != en1990 ] || export COMPARE_SHORT=1
  run "$kind-old-create" "$OLD" "$CATALOG" "$models" "$app"; run "$kind-new-create" "$NEW" "$CATALOG" "$models" "$app"; same "$kind-old-create" "$kind-new-create"
  source="$G/$kind-old-create/space"
  run "$kind-old-open" "$OLD" "$CATALOG" "$models" - "$source"; run "$kind-new-open" "$NEW" "$CATALOG" "$models" - "$source"; same "$kind-old-open" "$kind-new-open"
  [ $kind = note ] || continue
  rm -rf "$G/damaged"; mkdir -p "$G/damaged"; cp -R "$source/.semio" "$G/damaged/.semio"
  python3 - "$G/damaged/.semio" <<'PY'
import pathlib, sys
files = [p for p in pathlib.Path(sys.argv[1]).rglob("*") if p.is_file()]
largest = max(files, key=lambda p: p.stat().st_size)
data = largest.read_bytes(); largest.write_bytes(data[: len(data) // 2])
print("cut", largest.name, len(data), "->", len(data) // 2)
PY
  run "$kind-old-damaged" "$OLD" "$CATALOG" "$models" - "$G/damaged"; run "$kind-new-damaged" "$NEW" "$CATALOG" "$models" - "$G/damaged"; same "$kind-old-damaged" "$kind-new-damaged"
  export COMPARE_CANCEL=1500
  run "$kind-old-cancel" "$OLD" "$CATALOG" "$models" - "$source"; run "$kind-new-cancel" "$NEW" "$CATALOG" "$models" - "$source"; same "$kind-old-cancel" "$kind-new-cancel"
  unset COMPARE_CANCEL
done
echo "== times"; for f in "$G"/*/times.json; do echo "$(basename "$(dirname "$f")") $(cat "$f")"; done
