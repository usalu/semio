#!/usr/bin/env bash
# 🔁️ Reinstalls repo until it succeeds, then runs the BIM model crate tests (release, opt-level 1), retrying on capacity refusals.
cd "$(dirname "$0")/../../../../../../.." || exit 1
T="$(dirname "$0")"; G="$T/🗑️generated/native"; mkdir -p "$G"
installing() { pgrep -f 'g/[0-9a-f]+/repo run repo-mcp' >/dev/null; }
for i in $(seq 1 8); do
  while installing; do sleep 10; done
  repo run repo-mcp:install > "$G/reinstall.out" 2>&1; rc=$?
  r=$(ls -td .cache/f/runs/* | head -1)
  echo "install $i $(date +%H:%M) rc=$rc $(grep -o '"firstFailure":{[^}]*}' "$r/run.json" | cut -c1-220)"
  [ $rc -eq 0 ] && break
  sleep 20
done
[ $rc -eq 0 ] || { echo "install-failed"; exit 1; }
for i in $(seq 1 40); do
  echo "attempt $i $(date +%H:%M)"
  CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_INCREMENTAL=0 repo cargo --store=shared --configuration=release --parallelism=4 -- test -p semio-s-artifact-bim-model > "$G/run9-$i.out" 2>&1; rc=$?
  echo "attempt-exit $rc"; grep -E "^test result|First failure|^error\[" "$G/run9-$i.out" | head -5
  case $rc in 2|3) sleep 90;; *) break;; esac
done
echo "exit $rc"
