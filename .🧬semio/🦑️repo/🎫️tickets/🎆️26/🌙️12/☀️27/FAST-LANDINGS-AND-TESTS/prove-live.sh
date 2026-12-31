#!/bin/sh
# 🌱️ Runs named test files on live's own text on the hub, one command. Start through hub-slot.py. Usage: sh prove-live.sh <file with one test path per line>
export SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0; unset SEMIO_CAS_ROOT
T="$(cd "$(dirname "$0")" && pwd -P)"; cd "${T%/.🧬semio/*}" || exit 9; L="$1"; [ -s "$L" ] || { echo "no test file named"; exit 4; }; shift
while IFS= read -r f; do set -- "$@" "$f"; done < "$L"; echo "start $(date +%T), $# files"
repo test-file --language=en "$@"; r=$?; echo "prove-live exit $r $(date +%T)"; exit $r
