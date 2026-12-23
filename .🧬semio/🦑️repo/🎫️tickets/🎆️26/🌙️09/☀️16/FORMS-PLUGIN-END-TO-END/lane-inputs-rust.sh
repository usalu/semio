#!/bin/sh
# 🔎️ Checks or tests the framework crates of the inputs lane: lane-inputs-rust.sh <log-name> <check|test> <crate...>
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../../../../../.." && pwd); cd "$root" || exit 2
name=$1; mode=$2; shift 2
packages=""; for crate in "$@"; do packages="$packages -p $crate"; done
if [ "$mode" = test ]; then verb='test --no-fail-fast'; else verb='check --tests --keep-going'; fi
log="$here/🗑️generated/rust/$name.log"; mkdir -p "$here/🗑️generated/rust"; export SEMIO_REMOTE_CACHE_UPLOAD=false
repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=never --language=en -- $verb --manifest-path Cargo.toml $packages > "$log" 2>&1
code=$?; echo "EXIT $code $(date '+%H:%M:%S')" >> "$log"
grep -E '^error|could not compile|test result:|^test .*FAILED|^EXIT|refused|tempfail' "$log" | cut -c1-300 | head -60
exit $code
