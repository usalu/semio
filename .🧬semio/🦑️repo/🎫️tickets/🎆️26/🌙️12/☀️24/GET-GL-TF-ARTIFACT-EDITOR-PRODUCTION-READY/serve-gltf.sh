#!/bin/zsh
# 🧊 Serves the glTF playground (React, prototype) from the repository root; the log and exit status land in 🗑️generated.
ticket=${0:A:h}
cd "$ticket/../../../../../../.."
log="$ticket/🗑️generated/dev.log"
mkdir -p "${log:h}"
print "start $(date +%T)" > "$log"
SEMIO_LANGUAGE=en repo capacity run --memory=${SERVE_MEMORY:-1000} -- repo ./📜️script.ts dev playground stdio-gltf react prototype --source-cut "$@" >> "$log" 2>&1
print "exit $? $(date +%T)" >> "$log"
