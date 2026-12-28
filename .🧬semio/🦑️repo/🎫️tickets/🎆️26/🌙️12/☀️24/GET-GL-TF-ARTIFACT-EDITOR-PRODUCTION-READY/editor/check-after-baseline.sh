#!/bin/zsh
# 🔁️ Waits for the queued editor check to end, then starts exactly one new check of the editor crate through the repo compiler gate.
ticket=${0:A:h:h}
cd "$ticket/../../../../../../.."
log="$ticket/🗑️generated/editor"
while pgrep -f "check -p semio-s-artifact-stdio-gltf-editor" >/dev/null; do sleep 30; done
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-stdio-gltf-editor --lib > "$log/second.log" 2>&1
print "status $?" >> "$log/second.log"
