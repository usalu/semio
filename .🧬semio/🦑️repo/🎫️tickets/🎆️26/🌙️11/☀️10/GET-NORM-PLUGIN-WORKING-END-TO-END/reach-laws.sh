#!/bin/sh
# 🛰️ usage: reach-laws.sh <norm>…: runs the reach laws of each norm editor of ~/norm-frozen, then drops that norm's compiled units from ~/norm-proof/b.
T=$(cd "$(dirname "$0")" && pwd)
for n in "$@"; do
  case $n in [0-9]*) stem=en$n ;; *) stem=$n ;; esac
  reach() { JOBS=$1 GRANT=$2 python3 -I "$T/norm-tests.py" "$n" editor every_number_of_the_default_document every_selectable_row window retained_surface_budget; }
  reach 2 2600
  if grep -q 'memory warden' "$T/🗑️generated/rustB/build-$n.txt"; then echo "$n: warden cancelled at 2600"; reach 1 3200; fi
  python3 -I - "$stem" <<'PY'
import glob, os, re, shutil, sys
build, stem = os.path.expanduser("~/norm-proof/b/build/debug"), sys.argv[1]
for folder in glob.glob(f"{build}/build/semio-s-artifact-norm-{stem}") + glob.glob(f"{build}/build/semio-s-artifact-norm-{stem}-*"):
    shutil.rmtree(folder, ignore_errors=True)
for path in glob.glob(f"{build}/deps/*semio_s_artifact_norm_{stem}[_-]*"):
    os.remove(path)
PY
done
echo REACH DONE
