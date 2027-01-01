#!/bin/zsh
# ❓️ The long rounds of the questions trial: 100 waiting files at 200 ms, one waiting file at 500 ms, each watched for 15 minutes.
K="${0:A:h}"; H="$HOME/.local/share/semio"
for a in "200 100" "500 1"; do set -- ${=a}; repo capacity run --memory=1024 -- env TRIAL=questions-trial.py zsh "$K/base-trial.sh" "$H/second-build-program-15/repo" "$H/trial-questions-$1-$2" --expect=today --old=/Users/Shared/semio-store/v1/native/darwin-aarch64/001797831175781-fb1d489bee6b1ff4/repo --lib="$K/🗑️generated/store-questions.dylib" --ms=$1 --cases=$2 --times=1 --quick=0 --slow=900 --no-list 2>&1 | grep --line-buffered -E "^RESULT|rror"; done
