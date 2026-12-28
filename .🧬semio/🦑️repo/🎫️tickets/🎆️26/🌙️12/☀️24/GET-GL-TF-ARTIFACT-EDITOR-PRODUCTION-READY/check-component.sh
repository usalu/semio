#!/bin/zsh
# 🧩️ Type-checks the mesh component (glTF, OBJ, STL, PLY, LAS) for the browser target through the gate, without the project graph; repeats only when the memory queue, not the code, stopped it.
ticket=${0:A:h}
cd "$ticket/../../../../../../.."
log="$ticket/🗑️generated/build/component-check.log"
mkdir -p "${log:h}"
for attempt in 1 2 3 4 5 6; do
  print "attempt $attempt $(date +%T)" > "$log"
  CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=${UNIFICATION:-selected} SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --keep-going --manifest-path "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔺️mesh/🧩️component/📦️packages/🦀️rust/Cargo.toml" -p semio-hub-stdio-mesh-component --lib --target wasm32-wasip2 >> "$log" 2>&1
  code=$?
  print "status $code $(date +%T)" >> "$log"
  (( code == 0 )) && exit 0
  grep -qE '^error(\[E[0-9]+\]|: [^c])|Refreshing the Cargo.lock' "$log" && exit $code
  sleep 20
done
exit $code
