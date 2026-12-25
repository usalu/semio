#!/bin/sh
# ⛓️ Goes from the queued Forms check to a filled app catalogue without a pause and stops at the first failing step: site-chain.sh <check-log-name> [prototype|release]
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../../../../../.." && pwd); cd "$root" || exit 2
check="$here/🗑️generated/rust/$1.log"; profile=${2:-prototype}; out="$here/🗑️generated/site"; mkdir -p "$out"
[ -f "$check" ] || { echo "site-chain.sh <check-log-name> [prototype|release]" >&2; exit 2; }
export SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_LANGUAGE=en
until grep -q '^EXIT' "$check"; do pgrep -f "rust-run.sh [a-z]* $1" >/dev/null || { sleep 5; grep -q '^EXIT' "$check" || { echo "STOP check: ended without a result"; exit 11; }; }; sleep 20; done
grep -q '^EXIT 0' "$check" || { echo "STOP check: $(grep -c '^error' "$check") error lines"; grep -E '^error|could not compile' "$check" | sort | uniq -c | sort -rn | head -40; exit 12; }
step() { name=$1; shift; echo "STEP $name $(date '+%H:%M:%S')"; "$@" > "$out/$name.log" 2>&1; code=$?; [ $code = 0 ] || { echo "STOP $name exit $code"; grep -E '^error|rror:|refused|mismatch' "$out/$name.log" | head -20 | cut -c1-300; tail -5 "$out/$name.log" | cut -c1-300; exit 13; }; }
step "describe-$profile" repo components describe forms playbook-module-procedural --profile "$profile"
cd '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry' || exit 2
step catalogue repo ./📜️script.ts generate
echo "DONE $(date '+%H:%M:%S')"
