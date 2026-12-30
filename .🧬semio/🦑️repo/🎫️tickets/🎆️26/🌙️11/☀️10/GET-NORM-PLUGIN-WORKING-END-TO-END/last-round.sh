#!/bin/sh
# 🏁️ usage: last-round.sh [<norm>…]: runs every norm of ~/norm-frozen once, its own laws, scene, examples and viewer unfiltered, then the reach, window and name laws of its editor, and drops its compiled units.
T=$(cd "$(dirname "$0")" && pwd)
G="$T/🗑️generated/rustB"
[ $# -gt 0 ] || set -- shared 1990 1991 1992 1993 1994 1995 1996 1997 1998 1999 din16798 din18599 din4108 iso16757 vdi3805
mkdir -p "$G"
step() {
  touch "$G/step.mark"
  JOBS=2 GRANT=2600 python3 -I "$T/norm-tests.py" "$@" --nocapture
  if grep -q 'memory warden' "$G/build-$1.txt"; then echo "$1: warden cancelled at 2600"; JOBS=1 GRANT=3200 python3 -I "$T/norm-tests.py" "$@" --nocapture; fi
  find "$G" -name "test-$1-*.txt" -newer "$G/step.mark" -exec grep -ah '^\[names\]' {} + | cut -c1-260
}
for n in "$@"; do
  find "$G" -name "test-$n-*.txt" -delete
  if [ "$n" = shared ]; then step shared '^semio-s-plugin-norm-.*'; continue; fi
  case $n in [0-9]*) stem=en$n ;; *) stem=$n ;; esac
  step "$n" '!editor'
  step "$n" editor every_number_of_the_default_document every_selectable_row window retained_surface_budget
  python3 -I - "$stem" <<'PY'
import glob, os, shutil, sys
build, stem = os.path.expanduser("~/norm-proof/b/build/debug"), sys.argv[1]
for folder in glob.glob(f"{build}/build/semio-s-artifact-norm-{stem}") + glob.glob(f"{build}/build/semio-s-artifact-norm-{stem}-*"):
    shutil.rmtree(folder, ignore_errors=True)
for path in glob.glob(f"{build}/deps/*semio_s_artifact_norm_{stem}[_-]*"):
    os.remove(path)
PY
done
echo ROUND DONE
