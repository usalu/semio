#!/bin/zsh
# 🧪️ Runs the Rust tests of the glTF crates and the scene lane one crate at a time; arguments limit the run to the named crates. Repeats a crate only when the memory queue, not a test, stopped it. `TEST_JOBS` limits the parallel compilers, `TEST_TARGET` selects another target than the library (for example `--test registered_surfaces`).
ticket=${0:A:h}
cd "$ticket/../../../../../../.."
out="$ticket/🗑️generated/tests"
mkdir -p "$out"
crates=("$@")
(( $# )) || crates=(semio-s-artifact-stdio-gltf-draco semio-s-artifact-stdio-gltf-model semio-s-artifact-stdio-gltf-mutations semio-s-artifact-stdio-gltf-editor semio-ui-scene semio-framework-3d-mesh-operations semio-framework-3d-inertia)
failed=0
for crate in $crates; do
  log="$out/$crate.log"
  for attempt in 1 2 3 4; do
    print "attempt $attempt $(date +%T)" > "$log"
    SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype ${TEST_JOBS:+--parallelism=$TEST_JOBS} -- test -p $crate ${=TEST_TARGET:---lib} --no-fail-fast >> "$log" 2>&1
    code=$?
    print "status $code $(date +%T)" >> "$log"
    (( code == 0 )) && break
    grep -qE '^test result:|^error(\[E[0-9]+\]|: [^c])' "$log" && break
    sleep 30
  done
  (( code )) && failed=1
  print "== $crate: status $code; $(grep '^test result:' "$log" | tail -1)"
  grep -E '^test .*FAILED$|^error' "$log" | sort -u | head -40
done
exit $failed
