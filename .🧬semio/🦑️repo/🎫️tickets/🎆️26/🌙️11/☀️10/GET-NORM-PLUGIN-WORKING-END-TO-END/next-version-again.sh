#!/bin/sh
# 🔁️ usage: next-version-again.sh <item>…: repeats the laws of the next-version batch that changed after their first run on ~/norm-frozen, item by item, then drops the norm's compiled units.
T=$(cd "$(dirname "$0")" && pwd)
reach="every_number_of_the_default_document every_selectable_row window retained_surface_budget"
for item in "$@"; do
  case $item in
    shared) n=shared; parts='^semio-s-plugin-norm-app-surface.*'; filter= ;;
    din18599) n=din18599; parts=editor; filter=reachable_by_touch ;;
    vdi3805) n=vdi3805; parts=checks+inferences+editor+viewer+.+scene; filter= ;;
    1993) n=1993; parts=checks+scene+examples+editor+mutations+inferences+.; filter= ;;
    1998) n=1998; parts=.; filter= ;;
    *) n=$item; parts=editor; filter=$reach ;;
  esac
  case $n in [0-9]*) stem=en$n; features=semio-s-artifact-norm-en$n-model/test-support ;; *) stem=$n; features= ;; esac
  [ "$parts" != editor ] || features=
  run() { FEATURES=$features JOBS=$1 GRANT=$2 python3 -I "$T/norm-tests.py" "$n" "$parts" $filter --nocapture; }
  mark="$T/🗑️generated/rustB/batch.mark"; mkdir -p "$T/🗑️generated/rustB"; touch "$mark"
  run 2 2600
  if grep -q 'memory warden' "$T/🗑️generated/rustB/build-$n.txt"; then echo "$item: warden cancelled at 2600"; run 1 3200; fi
  find "$T/🗑️generated/rustB" -name "test-$n-*.txt" -newer "$mark" -exec grep -ah '^\[names\]' {} + | cut -c1-220
  [ "$n" = shared ] && continue
  python3 -I - "$stem" <<'PY'
import glob, os, shutil, sys
build, stem = os.path.expanduser("~/norm-proof/b/build/debug"), sys.argv[1]
for folder in glob.glob(f"{build}/build/semio-s-artifact-norm-{stem}") + glob.glob(f"{build}/build/semio-s-artifact-norm-{stem}-*"):
    shutil.rmtree(folder, ignore_errors=True)
for path in glob.glob(f"{build}/deps/*semio_s_artifact_norm_{stem}[_-]*"):
    os.remove(path)
PY
done
echo BATCH DONE
