#!/bin/sh
# 🧷️ The official run of named test files of one stage in the hub's overlay, with the checker. Start through hub-slot.py. Usage: sh prove-official.sh <stage> <file with one test path per line>
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0; unset SEMIO_CAS_ROOT
T="$(cd "$(dirname "$0")/.." && pwd -P)"; cd "${T%/.🧬semio/*}" || exit 9
S="$HOME/.local/share/semio/$1"; L="$2"; [ -s "$L" ] || { echo "no test file named"; exit 4; }; shift 2
while IFS= read -r f; do set -- "$@" "$f"; done < "$L"; echo "start $(date +%T), $# files"
python3 -I "$T/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "$S" timeout --signal=TERM 2580 repo stage test "$S" --language=en -- "$@"
r=$?; echo "prove-official exit $r $(date +%T)"; exit $r
