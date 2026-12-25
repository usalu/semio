#!/bin/sh
# 🧊️ Compiles crates of one workspace in the frozen copy: copy-build.sh <log-name> <build|check|test> <prototype|release> <manifest> <cargo arguments>...
here=$(cd "$(dirname "$0")" && pwd -P); APP=${APP:-/private/tmp/claude-501/formsapp}; log="$here/🗑️generated/rust/$1.log"; verb=$2; profile=$3; manifest=$4; shift 4; cd "$APP" || exit 2
for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p;s/^\(CARGO_[A-Z0-9_]*\)=.*/\1/p'); do unset "$name"; done
PATH=$(printf %s "$PATH" | tr ":" "\n" | grep -vx /usr/local/bin | paste -sd: -); export PATH SEMIO_WORKSPACE_ROOT="$APP" SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off SEMIO_REMOTE_CACHE_UPLOAD=false
echo "START $(date '+%H:%M:%S')" > "$log"
repo cargo --store=shared --configuration="$profile" --offload=never --language=en -- update --workspace --offline --manifest-path "$manifest" >> "$log" 2>&1
repo cargo --store=shared --configuration="$profile" --parallelism="${JOBS:-2}" --offload=never --language=en -- $verb --keep-going --manifest-path "$manifest" "$@" >> "$log" 2>&1
code=$?; echo "EXIT $code $(date '+%H:%M:%S')" >> "$log"; exit $code
