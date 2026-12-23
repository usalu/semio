#!/bin/sh
# 🧪️ Runs the tests of every Flow core crate in one `repo cargo` call: rust-core-all.sh <log-name> [crate...]
here=$(cd "$(dirname "$0")" && pwd)
cd /Users/ueli/Documents/semio || exit 2 ; export SEMIO_REMOTE_CACHE_UPLOAD=false
log="$here/🗑️generated/rust-local/$1.log"; shift
[ $# -gt 0 ] || set -- semio-os-kernel-neural-engine-model semio-os-kernel-neural-engine-registry semio-os-kernel-neural-engine semio-os-flow-operators semio-os-flow-drawing semio-os-infinite-board-dag-model semio-os-flow-artifact-nodes semio-os-flow-host-source
packages=""; for p in "$@"; do packages="$packages -p $p"; done
echo "START $(date '+%H:%M:%S') $*" > "$log"
repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=never --language=en -- test --manifest-path Cargo.toml$packages --no-fail-fast >> "$log" 2>&1
echo "EXIT $? $(date '+%H:%M:%S')" >> "$log"
grep -E "test result:|^error(\[E[0-9]+\])?:|^EXIT|^test .*FAILED|could not compile" "$log" | cut -c1-300 | head -80
