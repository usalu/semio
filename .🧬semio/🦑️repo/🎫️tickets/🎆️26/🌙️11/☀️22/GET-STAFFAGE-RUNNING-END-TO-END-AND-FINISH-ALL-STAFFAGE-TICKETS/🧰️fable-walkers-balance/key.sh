#!/bin/zsh
# 🎹️ Keys one person with gait.ts (run it as a job of worker.sh): key.sh <asset id> <clip[,clip…]> [<params json>] [<iterations>]. The catalog file of this moment is kept as `$KEEP/base/<id>.json` (and the first one ever seen as `$KEEP/first/<id>.json`), the candidate is written to `$KEEP/cand/<id>.json` (outside the repo) and the log to `$G/key/<id>.txt`; the parameters are kept in `params/<id>.json` when given.
source "${0:A:h}/env.sh"; cd "$R"
id="$1"; clips="$2"; mkdir -p "$KEEP/base" "$KEEP/cand" "$G/key" "$L/params"
[[ -n "$3" ]] && print -r -- "$3" > "$L/params/$id.json"
params="{}"; [[ -f "$L/params/$id.json" ]] && params="$(cat "$L/params/$id.json")"
cp "$C/👤️humans/$id/🔣️.json" "$KEEP/base/$id.json"
mkdir -p "$KEEP/first"; [[ -f "$KEEP/first/$id.json" ]] || cp "$KEEP/base/$id.json" "$KEEP/first/$id.json"
rm -f "$KEEP/cand/$id.json"
"$B" "$L/gait.ts" --file "$KEEP/base/$id.json" --clip "$clips" --params "$params" --iterations "${4:-14}" --out "$KEEP/cand/$id.json" > "$G/key/$id.txt" 2>&1
grep -v '^  ok  \|^  fail' "$G/key/$id.txt" | tail -${TAIL:-12}
