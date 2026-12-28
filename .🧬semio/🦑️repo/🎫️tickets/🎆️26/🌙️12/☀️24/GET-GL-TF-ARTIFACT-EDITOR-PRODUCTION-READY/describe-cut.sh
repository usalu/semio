#!/bin/zsh
# 📸️ Builds the browser components of the glTF playground and writes their descriptors from a sealed copy of the sources, so that live edits cannot disturb the build and the project graph is not read. Arguments: the plugins (default stdio stdio-mesh).
ticket=${0:A:h}
cd "$ticket/../../../../../../.."
log="$ticket/🗑️generated/build/describe-cut.log"
mkdir -p "${log:h}"
(( $# )) || set -- stdio stdio-mesh
print "start $(date +%T)" > "$log"
SEMIO_LANGUAGE=en repo ./📜️script.ts components describe "$@" --profile prototype --snapshot-sources >> "$log" 2>&1
print "exit $? $(date +%T)" >> "$log"
