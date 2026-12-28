#!/bin/zsh
# ✅ Verifies the build lane's crates through the repo compiler gate, one run at a time.
ticket=${0:A:h}
cd "$ticket/../../../../../../.."
export SEMIO_LANGUAGE=en
run() { print "== $(date +%T) $*"; repo cargo --store=shared --configuration=prototype -- "$@" </dev/null 2>&1 | grep -E '^error|: error|error\[|test result|FAILED|panicked|Finished|refused|cancelled' | cut -c1-250; print "status ${pipestatus[1]}"; }
run test --manifest-path 🧰️framework/Cargo.toml -p semio-framework-3d-inertia -p semio-framework-3d-mesh-operations
run check --manifest-path 🧰️framework/Cargo.toml -p semio-framework-3d -p semio-framework-3d-mesh-quality -p semio-framework-3d-mesh-document
run check --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/⚡️idf/Cargo.toml -p semio-s-artifact-stdio-idf
run check --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.toml -p semio-s-artifact-stdio-idml
print "done $(date +%T)"
