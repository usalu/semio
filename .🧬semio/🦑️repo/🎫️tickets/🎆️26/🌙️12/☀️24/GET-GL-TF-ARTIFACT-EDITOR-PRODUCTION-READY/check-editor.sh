#!/bin/zsh
# 🦀️ One gated type check of the glTF editor crate and everything below it; repeats only when the memory queue, not the code, stopped it.
ticket=${0:A:h}
cd "$ticket/../../../../../../.."
log="$ticket/🗑️generated/editor/check.log"
mkdir -p "${log:h}"
for attempt in 1 2 3 4 5 6; do
  print "attempt $attempt $(date +%T)" > "$log"
  SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-stdio-gltf-editor "${@:---lib}" >> "$log" 2>&1
  code=$?
  print "status $code $(date +%T)" >> "$log"
  (( code == 0 )) && exit 0
  grep -qE '^error(\[E[0-9]+\]|: [^c])' "$log" && exit $code
  sleep 30
done
exit $code
