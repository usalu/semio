#!/bin/sh
# ⏱️ usage: drag-laws.sh build|only: builds, or runs one binary and one test at a time, the drag budget laws of every norm of ~/norm-frozen.
T=$(cd "$(dirname "$0")" && pwd)
for n in 1990 1991 1992 1993 1994 1995 1996 1997 1998 1999 shared; do
  case $n in
    shared) parts='~semio-s-plugin-norm-structural-scene+~semio-s-plugin-norm-app-surface' ;;
    1992) parts=scene+editor ;;
    *) parts=scene ;;
  esac
  case $n in shared) features= ;; *) features=semio-s-artifact-norm-en$n-model/test-support ;; esac
  mark="$T/🗑️generated/rustB/drag.mark"
  touch "$mark"
  FEATURES=$features RUN=$1 PARALLEL=1 GRANT=2600 JOBS=2 KIND=--all-targets python3 -I "$T/norm-tests.py" "$n" "$parts" drag --test-threads=1 --nocapture
  find "$T/🗑️generated/rustB" -name "test-$n-*.txt" -newer "$mark" -exec grep -ahE '\[latency\]|p95|panicked|FAILED' {} + | sed "s/^/$n load $(sysctl -n vm.loadavg | awk '{print $2}') | /" || true
done
