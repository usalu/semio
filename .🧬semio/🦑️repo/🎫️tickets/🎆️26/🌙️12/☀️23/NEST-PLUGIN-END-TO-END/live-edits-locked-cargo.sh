#!/bin/sh
# usage: live-edits-locked-cargo.sh <log> <check|tests|puzzle>... (run from the repository root; one hold of the shared build lock for the framework and puzzle checks of the live-edit trait change)
lock="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/build.lock"
exec /usr/bin/lockf -k "$lock" sh -c '
log=$1
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_OFFLOAD=never
run() {
  name=$1; shift
  repo cargo --store=shared --configuration=prototype --parallelism=4 --language=en -- "$@" >"$log.$name" 2>&1 & pid=$!
  i=0
  while kill -0 $pid 2>/dev/null; do
    sleep 5; i=$((i+5))
    if [ $i -ge 600 ] && ! grep -qE "Compiling|Checking|Finished|^error" "$log.$name"; then pkill -P $pid; kill $pid; echo "$name gave up: nothing compiled in 600 s"; exit 75; fi
  done
  wait $pid; code=$?; echo "$name exit $code"; [ $code -eq 0 ] || exit $code
}
shift
for step in "$@"; do
  case $step in
    check) run framework check -p semio-plugin -p semio-plugin-tool-run-turns ;;
    tests) run tests test --no-run -p semio-framework-tool-run -p semio-framework-tool-run-presentation -p semio-plugin-tests-06 -p semio-plugin-tests-07-3 -p semio-plugin-tests-09 -p semio-plugin-tests-13 ;;
    puzzle) run puzzle3d check --manifest-path "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.toml" -p semio-s-artifact-puzzle-3d-editor-modes -p semio-s-artifact-puzzle-3d-editor
      run puzzle5d check --manifest-path "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.toml" -p semio-s-artifact-puzzle-5d-puzzle5d ;;
  esac
done
' sh "$@"
