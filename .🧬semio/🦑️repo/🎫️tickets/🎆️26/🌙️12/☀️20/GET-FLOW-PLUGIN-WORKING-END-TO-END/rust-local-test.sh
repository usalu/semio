#!/bin/sh
# 🧪️ Runs one local `repo cargo test` over the given packages: rust-local-test.sh <log-name> <manifest> <crate>... (logs under 🗑️generated/rust-local)
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$here/🗑️generated/rust-local"
log="$here/🗑️generated/rust-local/$1.log"; manifest=$2; shift 2
packages=""; for p in "$@"; do packages="$packages -p $p"; done
cd /Users/ueli/Documents/semio || exit 2 ; export SEMIO_REMOTE_CACHE_UPLOAD=false
echo "COMMAND repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=never -- test --manifest-path $manifest$packages --no-fail-fast" > "$log"
repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=never --language=en -- test --manifest-path "$manifest"$packages --no-fail-fast >> "$log" 2>&1
echo "EXIT $?" >> "$log"
grep -E "^ +Running |^ +Doc-tests |test result:|^error(\[E[0-9]+\])?:|^EXIT|tempfail|capacity grant is not|panicked at|^test .*FAILED|warning: build failed" "$log" | cut -c1-600
