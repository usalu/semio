#!/bin/sh
# 🔁️ Reuses the exact held checkout after a release describe fails on a replaced emitter.
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"
generated="$ticket/🗑️generated"
snapshot="${SEMIO_PLAYGROUND_SNAPSHOT_ROOT:?set the exact held checkout root}"
export SEMIO_LAND_CACHE="${SEMIO_LAND_CACHE:?set the held checkout store}"
export SEMIO_LANGUAGE=en
if [ "${SEMIO_TICKET_BUILD_LOCKED:-}" != 1 ]; then
    SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$generated/remodel-turn.lock" /usr/bin/lockf -k "$generated/build.lock" sh "$0"
fi

log="$generated/playground/component-build.log"
status="$generated/playground/component-build.status"
archive="$generated/release-1226/component-build-ordinary-emitter.log.gz"
decision="$(repo tools exec --light python -- -I -c '
import gzip, hashlib, shutil, sys
from pathlib import Path
log, status, snapshot, archive = map(Path, sys.argv[1:])
text = log.read_text(encoding="utf-8", errors="replace")
if f"source root {snapshot} digest " not in text or not snapshot.is_dir() or status.stat().st_mtime < log.stat().st_mtime - 5:
    raise SystemExit("The completed native run or its retained source could not be verified")
if status.read_text().strip() == "0":
    print("already completed")
elif "Actual retained compiler origin or unchanged receipt differs" not in text:
    raise SystemExit("The native build failed for a different reason. Inspect its preserved log.")
else:
    with log.open("rb") as source, gzip.open(archive, "xb", compresslevel=6) as output:
        shutil.copyfileobj(source, output)
    with log.open("rb") as original, gzip.open(archive, "rb") as preserved:
        if hashlib.file_digest(original, "sha256").digest() != hashlib.file_digest(preserved, "sha256").digest():
            raise SystemExit("Could not preserve the previous native log")
    print("retry with retained emitter")
' "$log" "$status" "$snapshot" "$archive" | tail -1)"
case "$decision" in
    "already completed") printf '%s\n' "$decision"; exit 0 ;;
    "retry with retained emitter") printf '%s\n' "$decision" ;;
    *) exit 1 ;;
esac

copy="$HOME/.rb/pg"
repo tools exec --light python -- -I "$ticket/🐍️release-emitter-pin.py" "$PWD" "$copy" --apply
export SEMIO_PLAYGROUND_REFRESH=off SEMIO_PLAYGROUND_COPY="$copy" SEMIO_PLAYGROUND_SNAPSHOT_ROOT="$snapshot"
exec repo capacity run --memory=1024 --cpu=2 -- sh "$ticket/🐍️playground-component.sh"
