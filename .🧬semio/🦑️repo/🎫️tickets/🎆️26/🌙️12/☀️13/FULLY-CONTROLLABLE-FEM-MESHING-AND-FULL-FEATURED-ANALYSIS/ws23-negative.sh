#!/bin/sh
# negative control: with the lateral rounds off the conformity tests must fail
F="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/⚙️engine/🧊️3d/🕸️meshing/🦀️.rs"
D="$(dirname "$0")"
sed -i 's/^const LATERAL_ROUNDS: usize = 4;/const LATERAL_ROUNDS: usize = 0;/' "$F"
"$D/ws23-ct.sh" t0 -p semio-s-artifact-fem-3d-engine conforming_tests -- --test-threads 4
sed -i 's/^const LATERAL_ROUNDS: usize = 0;/const LATERAL_ROUNDS: usize = 4;/' "$F"
