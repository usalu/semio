#!/bin/sh
# 🔎️ Like xlsx-laws-pinned.sh, but runs `cargo ${CARGO_VERB:-check} ${CARGO_FLAGS:---keep-going}`, so one pass reports the errors of every crate. PARALLELISM defaults to 4. Usage: xlsx-check-pinned.sh <name> <stage> <overlay> <cargo arguments...>
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../../../../.." && pwd)
out="$here/🗑️generated"
name=$1; stage=$2; overlay=$3; shift 3
[ -f "$overlay.sync.json" ] || { echo "no synced overlay at $overlay"; exit 2; }
if pgrep -f "repo stage cargo $stage " > /dev/null; then echo "a stage run still uses $overlay"; exit 2; fi
: > "$out/laws-pinned-files.txt"
for source in "$stage/tree" ${SNAPSHOT_ONLY:+"$SNAPSHOT_ONLY"}; do
  (cd "$source" && find . -type f) | while IFS= read -r file; do
    cmp -s "$source/$file" "$overlay/$file" && continue
    mkdir -p "$(dirname "$overlay/$file")" && cp "$source/$file" "$overlay/$file.new" && mv -f "$overlay/$file.new" "$overlay/$file" && echo "wrote $file"
  done >> "$out/laws-pinned-files.txt"
done
cd "$root" || exit 2
.venv/bin/python -I - "$stage/stage.json" "$overlay" <<'PY' >> "$out/laws-pinned-files.txt"
import json, os, sys
for path in json.load(open(sys.argv[1], encoding="utf-8")).get("deletes", []):
    if os.path.lexists(os.path.join(sys.argv[2], path)):
        os.remove(os.path.join(sys.argv[2], path))
        print("deleted", path)
PY
echo "SUITE $name START $(date +%T) disk $(df -g "$root" | awk 'NR==2{print $4}')GiB, $(wc -l < "$out/laws-pinned-files.txt" | tr -d ' ') file(s) changed" | tee -a "$out/laws-status.txt"
SEMIO_LAND_OVERLAY_ROOT="$overlay" SEMIO_WORKSPACE_ROOT="$root" SEMIO_MACHINE_STATE_DIRECTORY="$root/.cache" repo cargo --parallelism="${PARALLELISM:-4}" --store=shared --configuration=prototype -- ${CARGO_VERB:-check} --manifest-path "$overlay/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml" --locked --offline ${CARGO_FLAGS:---keep-going} "$@" > "$out/laws-$name.log" 2>&1
code=$?
echo "SUITE $name EXIT $code $(date +%T)" | tee -a "$out/laws-status.txt"
echo "SUITES DONE $(date +%T)" | tee -a "$out/laws-status.txt"
exit $code
