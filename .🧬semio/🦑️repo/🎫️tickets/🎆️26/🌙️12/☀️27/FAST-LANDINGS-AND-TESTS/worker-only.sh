#!/bin/sh
# 🛰️ Tests, a type check or a Cargo check of a stage on open workers, never on the hub. Needs NO hub slot: do not start it through hub-slot.py.
#   sh worker-only.sh test      <stage|live> <test file>...
#   sh worker-only.sh typecheck <stage|live> <script>...
#   sh worker-only.sh cargo     <stage|live> <path to the Cargo.toml of one crate>
# <stage>: a name below ~/.local/share/semio, or a full path; `live`: the text of live alone. Paths start at the repo root.
# Exit: 0 green, 1 red, 2 usage, 3 no usable answer, 4 no case ran, 5 banned on workers, 75 no worker had room (nothing ran).
# WORKER_ONLY_MINUTES (60): how long to wait for room.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; cd /Users/ueli/Documents/semio || exit 2
[ -n "$WORKER_ONLY_TRIAL" ] || { echo "ON HOLD since 02:39, 29 December: too few workers are usable. Use the hub. / ANGEHALTEN: zu wenige Rechner sind nutzbar, bitte den Hub nutzen."; exit 75; }
[ $# -ge 3 ] || { sed -n '2,9p' "$T/worker-only.sh"; exit 2; }
[ "$1" != cargo ] || [ -n "$WORKER_ONLY_TRY_CARGO" ] || { echo "CARGO IS NOT READY HERE: a trial waited 15 minutes on a worker without compiling. Use the hub. / Cargo ist hier noch nicht nutzbar."; exit 2; }
if [ "$1" = test ]; then
python3 -I - "$T" "$@" <<'P'
import importlib.util,sys
try:
    T,_,_,*files=sys.argv[1:];s=importlib.util.spec_from_file_location('c',T+'/check-banned.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
    S=T.rsplit('/',2)[0]+'/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/banned-tests.md'
    rows=m.banned_rows(open(S,encoding='utf8').read());assert len(rows)>=14,len(rows);banned,_=m.real_paths(rows,files)
except Exception as e:print('BANNED LIST NOT READ, nothing ran:',type(e).__name__,e);sys.exit(5)
hit=[f for f in files if f in banned]
for f in hit:print('BANNED on workers, nothing ran:',f)
sys.exit(5 if hit else 0)
P
[ $? -eq 0 ] || exit 5; fi
unset SEMIO_CAS_ROOT; export SEMIO_REPO_SELF_REINSTALL=off SEMIO_REAL_LAUNCHD_TESTS=0 NO_COLOR=1
exec repo capacity run --memory=256 -- "$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)" "$T/worker-only.ts" "$@"
