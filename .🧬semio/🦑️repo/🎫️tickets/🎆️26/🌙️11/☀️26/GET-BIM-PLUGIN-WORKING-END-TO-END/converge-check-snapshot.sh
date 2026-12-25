#!/bin/sh
# converge-check.sh run from a frozen copy of the live tree (APFS clones outside the repository; unit cache, lanes and leases stay the live .cache).
#   converge-check-snapshot.sh take             take or refresh the frozen copy at $SNAPSHOT (default ~/.frz/ccl); live edits are re-copied until one pass is clean
#   converge-check-snapshot.sh renew <file>…    copy single live files into the copy (repository-relative or absolute; a file gone from live is removed)
#   converge-check-snapshot.sh [group…]         the check of converge-check.sh (1-schema 2-inferences 3-io 4-editor); log 🗑️generated/converge/check-snapshot.log
#   converge-check-snapshot.sh cargo <args>…    repo cargo in the copy with the same environment
# CHECK_WORKSPACE=<repository-relative workspace folder>: check that workspace instead of BIM; arguments are then crate names (none: all members).
T=$(cd "$(dirname "$0")" && pwd)
LIVE=$(cd "$T/../../../../../../.." && pwd)
export SNAPSHOT="${SNAPSHOT:-$HOME/.frz/ccl}"
case ${1:-} in
  take|renew) exec nice -n 19 python3 -I "$T/converge-snapshot-take.py" "$LIVE" "$SNAPSHOT" "$@" ;;
esac
[ -f "$SNAPSHOT/.taken.json" ] || { echo "no frozen copy at $SNAPSHOT; run: $0 take" >&2; exit 1; }
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STAGE_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" SEMIO_WORKSPACE_ROOT="$SNAPSHOT" SEMIO_MACHINE_STATE_DIRECTORY="$LIVE/.cache" SEMIO_SOURCE_SNAPSHOT_ORIGIN="$LIVE"
export SEMIO_SOURCE_SNAPSHOT_DIGEST=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["digest"])' "$SNAPSHOT/.taken.json")
cd "$SNAPSHOT" || exit 1
if [ "${1:-}" = cargo ]; then
  shift
  exec repo cargo --store=shared --configuration=prototype --parallelism=1 -- "$@"
fi
exec python3 -I - "$T" "$@" <<'PY'
import os,re,sys,subprocess
ticket,args=sys.argv[1],sys.argv[2:]
out=os.path.join(ticket,'🗑️generated','converge')
os.makedirs(out,exist_ok=True)
other=os.environ.get('CHECK_WORKSPACE')
if not other:
    source=open(os.path.join(ticket,'converge-check.sh'),encoding='utf-8').read().split("<<'PY'\n",1)[1].rsplit('\nPY',1)[0]
    sys.argv=['-',os.path.join(ticket,'converge-check.sh'),*args]
    exec(compile(source.replace("'check-all.log'","'check-snapshot.log'").replace("'--parallelism=2'","'--parallelism=1'").replace("'-j','2'","'-j','1'"),'converge-check.sh','exec'),{'__name__':'__main__'})
else:
    cmd=['repo','cargo','--store=shared','--configuration=prototype','--parallelism='+os.environ.get('CHECK_JOBS','1'),'--','check','-j',os.environ.get('CHECK_JOBS','1'),'--keep-going','--lib','--manifest-path',other.rstrip('/')+'/Cargo.toml']
    cmd+=[a for p in args for a in ('-p',p)] or ['--workspace']
    log=os.path.join(out,'check-snapshot-'+os.path.basename(other.rstrip('/'))+'.log')
    with open(log,'w') as f:
        r=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT).returncode
    print('exit',r,log,flush=True)
PY
