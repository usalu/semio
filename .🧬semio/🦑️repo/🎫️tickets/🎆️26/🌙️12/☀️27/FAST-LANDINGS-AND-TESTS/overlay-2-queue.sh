# OBSOLETE: overlay-2-stage is absorbed into landings-day-stage; queue landings-day-queue.sh instead.
exit 0
#!/bin/bash
# For the queue: the long landing test of overlay-2-stage in a scratch view of 5a8-1 + round-record-2-5a8 + overlay-2 (every red test repeated by name without overlay-2), then `repo stage typecheck` once the layers below are live.
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT=/Users/ueli/Documents/semio
cd "$ROOT" || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
BUN="$HOME/.bun/bin/bun"; [ -x "$BUN" ] || BUN=bun
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land'
TEST="$L/🧪️tests/🟦️.ts"
LOGS="$HERE/🗑️generated/overlay-2-logs"; mkdir -p "$LOGS"
python3 -I "$HERE/merge-overlay-2.py" "$ROOT" >"$LOGS/merge.log" 2>&1 || { tail -5 "$LOGS/merge.log"; echo "the merged stage does not build; not started"; exit 5; }
python3 -I "$HERE/🗑️generated/stage-bases.py" "$ROOT" 5a8-1-stage round-record-2-5a8-stage overlay-2-stage || echo "note: the files above changed below overlay-2; rebase their stage before landing"
WORK="$(mktemp -d /private/tmp/overlay-2.XXXXXX)"
trap 'rm -rf "$WORK"' EXIT
view() {
 mkdir -p "$1"
 nice -n 15 "$BUN" "$HERE/scratch-view.ts" "$1" "$2" "$TEST" || return
 python3 -I "$HERE/🗑️generated/stage-view.py" "$ROOT" "$1" "$2" "$TEST" '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🧪️tests' || return
 ln -sfn "$ROOT/.cache" "$1/.cache"
}
run() {
 local where=$1 log=$2; shift 2
 ( cd "$where" && NO_COLOR=1 nice -n 10 python3 -I -c 'import os,signal,subprocess,sys
child=subprocess.Popen(sys.argv[1:],start_new_session=True)
try: code=child.wait(timeout=2400)
except subprocess.TimeoutExpired: os.killpg(child.pid,signal.SIGKILL);child.wait();print("limit of 2400 s reached, ended pid",child.pid,flush=True);code=124
sys.exit(code if code>=0 else 128-code)' "$BUN" test --timeout 300000 "./$TEST" "$@" ) >"$log" 2>&1
}
view "$WORK/stage" 5a8-1-stage,round-record-2-5a8-stage,overlay-2-stage || exit 2
failed=0
begin=$SECONDS
run "$WORK/stage" "$LOGS/landing.log"; code=$?
echo "EXIT $code after $((SECONDS-begin)) s landing test ($LOGS/landing.log)"
grep -E '^\(fail\)|^limit of|^ +[0-9]+ (pass|fail)$' "$LOGS/landing.log"
if [ "$code" -ne 0 ]; then
 names="$(grep -E '^\(fail\) ' "$LOGS/landing.log" | sed -E 's/^\(fail\) //; s/ \[[0-9.]+m?s\]$//' | sort -u)"
 if [ -z "$names" ]; then failed=1; else
  view "$WORK/below" 5a8-1-stage,round-record-2-5a8-stage || exit 2
  count=0
  while IFS= read -r name; do
   count=$((count+1)); pattern="$(printf '%s' "$name" | sed -E 's/[][(){}.*+?^$|\\]/\\&/g')"
   run "$WORK/below" "$LOGS/below-$count.log" -t "$pattern"; based=$?
   echo "BELOW EXIT $based $name ($LOGS/below-$count.log)"
   [ "$based" -ne 0 ] || failed=1
  done <<<"$names"
 fi
fi
if python3 -I "$HERE/🗑️generated/stage-bases.py" "$ROOT" overlay-2-stage >/dev/null 2>&1; then
 repo stage typecheck "$HOME/.local/share/semio/overlay-2-stage" --language en >"$LOGS/typecheck.log" 2>&1
 checked=$?
 echo "EXIT $checked typecheck ($LOGS/typecheck.log)"; tail -30 "$LOGS/typecheck.log"
 [ "$checked" -eq 0 ] || failed=1
else
 echo "typecheck not run: live does not yet hold the bases of overlay-2 (land 5a8-1 and round-record-2-5a8 first, then run again)"
 failed=1
fi
echo "EXIT $failed all"
exit $failed
