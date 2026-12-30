#!/bin/zsh
# 🧪️ Runs test files in one `repo test-file` call (one snapshot for all of them) under the slot limiter: `run-suites.sh <log-name> <quick|long> <name>...` (a name is a folder of staffage `🧪️tests`, or `react/<folder>`). The verdict of every file is appended to `🗑️generated/integration/summary.txt`.
K=${0:A:h}
ROOT=${K:h:h:h:h:h:h:h}
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"
log="$K/🗑️generated/integration/$1.log"
level=$2
shift 2
mkdir -p "${log:h}"
cd "$ROOT"
export SEMIO_PYTHON="${SEMIO_PYTHON:-$ROOT/.venv/bin/python}"
export SEMIO_TEST_FILE_OFFLOAD="${SEMIO_TEST_FILE_OFFLOAD:-never}"
files=()
for name in "$@"; do
  if [[ $name == react/* ]]; then dir="$S/🎯️targets/⚛️react/🧪️tests/${name#react/}"; else dir="$S/🧪️tests/$name"; fi
  found=("$dir"/🟦️.ts(N) "$dir"/🟦️.tsx(N))
  files+=("${found[1]}")
done
python3 "$K/slot.py" repo test-file --level=$level --language=en "${files[@]}" > "$log" 2>&1
echo "$log:t exit=$?" >> "${log:h}/summary.txt"
grep -E "^(passed|FAILED|SKIPPED|errored) |^test-file:" "$log" >> "${log:h}/summary.txt"
