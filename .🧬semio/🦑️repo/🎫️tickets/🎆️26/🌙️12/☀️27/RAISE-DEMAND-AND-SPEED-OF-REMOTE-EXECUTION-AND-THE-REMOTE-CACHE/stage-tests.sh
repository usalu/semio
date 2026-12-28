#!/bin/sh
# 🧪️ Runs the listed test files of one stage in one queue place. Usage, from the checkout root: sh stage-tests.sh <stage> <file with test paths> <log file>
export SEMIO_REPO_SELF_REINSTALL=off
stage=$1; list=$2; log=$3; set --
while IFS= read -r file; do [ -n "$file" ] && set -- "$@" "$file"; done < "$list"
repo stage test "$stage" --language=en -- "$@" > "$log" 2>&1; code=$?
echo "tests exit $code"; exit $code
