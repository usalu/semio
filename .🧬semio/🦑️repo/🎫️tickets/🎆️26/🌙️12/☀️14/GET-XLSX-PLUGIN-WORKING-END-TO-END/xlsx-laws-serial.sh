#!/bin/sh
# 🧪️ Runs the XLSX law suites one after another through the managed Cargo route; arguments after the first name extra suites.
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../../../../.." && pwd)
out="$here/🗑️generated"
mkdir -p "$out"
lock="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock"
cd "$root/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx" || exit 2
run() {
  name=$1; shift
  free=$(df -g "$root" | awk 'NR==2{print $4}')
  if [ "$free" -lt "${MIN_DISK_GIB:-30}" ]; then echo "SUITE $name SKIPPED disk ${free}GiB" | tee -a "$out/laws-status.txt"; return 75; fi
  echo "SUITE $name START $(date +%T) disk ${free}GiB" | tee -a "$out/laws-status.txt"
  for attempt in 1 2 3 4 5; do
    (cd "$root" && .venv/bin/python -I "$here/repair-locks.py" --write "$lock") >> "$out/laws-locks.txt" 2>&1
    repo cargo --parallelism=4 --store=shared --configuration=prototype -- test --locked --offline --no-fail-fast "$@" > "$out/laws-$name.log" 2>&1
    code=$?
    grep -q 'cannot update the lock file' "$out/laws-$name.log" || break
    echo "SUITE $name lock went stale while waiting, attempt $attempt $(date +%T)" | tee -a "$out/laws-status.txt"
  done
  echo "SUITE $name EXIT $code $(date +%T)" | tee -a "$out/laws-status.txt"
  return $code
}
p=semio-s-artifact-stdio-xlsx-base
run formulas -p $p-calculation -p $p-vocabulary -p $p-shared-formula
run arrays -p $p --test array_mutation_laws --test mounted_store --test editor_laws --test mutation_laws
echo "SUITES DONE $(date +%T)" | tee -a "$out/laws-status.txt"
