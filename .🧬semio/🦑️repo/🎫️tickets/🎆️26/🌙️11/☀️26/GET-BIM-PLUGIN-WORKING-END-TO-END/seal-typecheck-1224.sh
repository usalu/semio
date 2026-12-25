#!/bin/sh
# Type check of the TypeScript files the seal fixes touched in ~/.frz/ccx, and of their importers, on this machine.
#   sh seal-typecheck-1224.sh [--dry-run]
T=$(cd "$(dirname "$0")" && pwd)
LIVE=$(cd "$T/../../../../../../.." && pwd)
SNAPSHOT="${SNAPSHOT:-$HOME/.frz/ccx}"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STAGE_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" SEMIO_WORKSPACE_ROOT="$SNAPSHOT" SEMIO_MACHINE_STATE_DIRECTORY="$LIVE/.cache"
cd "$SNAPSHOT" || exit 1
python3 -I - "$T/ccx-seal-fixes-1224.patch" "$@" <<'PY'
import os,re,sys,subprocess
patches=[os.path.join(os.path.dirname(sys.argv[1]),n) for n in ('ccx-seal-fixes-1224.patch','seal-a3-a4-a12-1224.patch','seal-stale-settle-1224.patch','seal-stale-fixtures-1224.patch','ccx-undo-from-live-1224.patch')]
files=sorted({m[1] for p in patches for l in open(p,encoding='utf-8') if (m:=re.match(r'\+\+\+ b/([^\t\n]+\.tsx?)',l)) and os.path.isfile(m[1])})
sys.exit(subprocess.run(['repo','typecheck','--local',*sys.argv[2:],'--',*files]).returncode)
PY
