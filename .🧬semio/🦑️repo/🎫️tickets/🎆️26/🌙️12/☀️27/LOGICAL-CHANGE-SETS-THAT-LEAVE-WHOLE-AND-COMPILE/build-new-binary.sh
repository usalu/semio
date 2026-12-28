#!/bin/zsh
# usage: build-new-binary.sh <build|tests|check|all> <scratch folder>; run from anywhere; installs, publishes, approves and seals nothing
set -u; STEP=$1; OUT=${2:A}; T=${0:A:h}; ROOT=/Users/ueli/Documents/semio; cd "$ROOT" || exit 2; mkdir -p "$OUT/tmp"
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
P=(semio-framework-replica-git semio-framework-replica-tiers semio-framework-replica-journal semio-framework-replica-supervisor semio-framework-replica-native semio-framework-replica-engine-refresh semio-framework-replica-engine semio-framework-replica-daemon)
strict() { sandbox-exec -p "(version 1)(allow default)(deny file-write*)(allow file-write* (subpath \"$OUT\") (literal \"/dev/null\") (subpath \"/dev/fd\"))(deny process-exec (literal \"/bin/launchctl\"))" "$@"; }
state() { { ls -laT /Users/Shared/semio-store/v1/native/*/ "$HOME/Library/Application Support/semio/fleet/entry/native" "$HOME/.local/share/semio/repo/g"; ls /Users/Shared/semio-store/v1/native/*/*/; } 2>/dev/null | grep -v -e '\.lock' -e ' \.\.$' | shasum -a 256; }
free() { df -k /System/Volumes/Data | awk 'END{print int($4/1048576)}'; }
START=${MIN_START_GIB:-30} FLOOR=${MIN_FREE_GIB:-16}; first=$(free); echo "free at the start: $first GiB"
[[ $STEP == check || $first -ge $START ]] || { echo "not started: less than $START GiB free"; exit 3; }
least=$first
limited() {
 sandbox-exec -f "$T/no-publish.sb" "$@" & local child=$! now
 while kill -0 $child 2>/dev/null; do
  now=$(free); (( now < least )) && least=$now
  if (( now < FLOOR )); then echo "stopped: only $now GiB free"; kill -TERM $child; wait $child; exit 3; fi
  sleep 5
 done
 wait $child
}
before=$(state); code=0
if [[ $STEP == build || $STEP == all ]]; then
 limited repo cargo --store=shared --configuration=release --capture="$OUT/build.json" -- build --locked -p semio-framework-repo-cli --bin repo || exit 1
 file=$(python3 -I -c 'import json,sys
def walk(v):
 if isinstance(v,dict):
  for x in v.values(): yield from walk(x)
 elif isinstance(v,list):
  for x in v: yield from walk(x)
 elif isinstance(v,str) and v.endswith("/repo"): yield v
print(next(iter(walk(json.load(open(sys.argv[1])))),""))' "$OUT/build.json")
 [[ -f $file ]] || { echo "no artifact named in $OUT/build.json"; exit 1; }
 cp "$file" "$OUT/repo" && shasum -a 256 "$OUT/repo"
fi
if [[ $STEP == check || $STEP == all ]]; then
 [[ -x $OUT/repo ]] || { echo "no $OUT/repo"; exit 1; }
 HOME="$OUT/tmp" TMPDIR="$OUT/tmp" strict "$OUT/repo" replica self-check --boot-seconds 60 | tee "$OUT/self-check.json"; [[ ${pipestatus[1]} == 0 ]] || code=1
fi
if [[ $STEP == tests || $STEP == all ]]; then
 for p in $P; do echo "== $p"; limited repo cargo --store=shared --configuration=prototype -- test --locked -p $p > "$OUT/test-$p.log" 2>&1 || { echo "$p: failed"; code=1; }; grep -E "^test result|FAILED|panicked|^error" "$OUT/test-$p.log"; done
fi
[[ $before == $(state) ]] && echo "store, entry and installed generations unchanged" || { echo "CHANGED: store, entry or installed generations"; code=1; }
echo "least free space seen: $least GiB, $(( first - least )) GiB below the start"
exit $code
