#!/bin/zsh
# 🦀️ Direct cargo (repo capacity run needs the b/d cache image link, absent after the 19:04 store loss). Serial rust acceptance gates (one cargo at a time); usage: ./rust-gates-run.sh name...  (names as in the case below). Logs: 🗑️generated/rust-gates-NAME.txt, statuses: 🗑️generated/rust-gates-status.txt
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated; mkdir -p $G
P=$R/✏️s/🔌️plugins/🏭️process; X=$P/🗿️artifacts/🧊️process3d; H=$R/🌎️hub/🧩️compositions/🏭️process; D=$R/🌎️hub/🧩️compositions/🎪️demonstrator
O=$R/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍎️tests-01/📦️packages/🦀️rust
export SEMIO_LANGUAGE=en
step() { local name=$1 mem=$2 dir=$3; shift 3
  ( cd "$dir" && CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER="$T/native-acceptance-rustc.sh" CARGO_TARGET_DIR=$G/native-tests/target CARGO_BUILD_BUILD_DIR=$G/native-tests/build CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off env SEMIO_BUILD_PARALLEL=${GATE_JOBS:-2} "$T/hub-cargo.sh" test --no-fail-fast "$@" ) > $G/rust-gates-$name.txt 2>&1
  echo "$name status=$? $(date +%T)" >> $G/rust-gates-status.txt; }
F=$R/🧰️framework
for n in "$@"; do case $n in
  shared-typed-operations) step $n 3072 "$O" --lib typed_command_full_operation_tests;;
  process3d) RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1 step $n 4096 "$X" --workspace;;
  process3d-host-envelope) step $n 3072 "$X/🔨️modules/🏠️host/🧰️owned/📦️packages/🦀️rust" --lib document_maximum_is_the_store;;
  plugin-document-archive-load) step $n 3072 "$O/../../../../🗃️document/📦️packages/🦀️rust" --lib document_archive_load;;
  plugin-refusal-load-fault-laws) step $n 3072 "$O/../../../../🗃️document/📦️packages/🦀️rust" --lib refusal_load_fault_laws;;
  viewer-mounted-copy-archive) step $n 4096 "$X/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust" --test mounted-copy-archive;;
  kernel-history-framework-notices) step $n 3072 "$F/🔨️modules/🎠️kernel/📜️history/📦️packages/🦀️rust" framework_notices;;
  kernel-framework-notices) step $n 3072 "$F/🔨️modules/🎠️kernel/📦️packages/🦀️rust" framework_notices;;
  process3d-sqlite) PATH="/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH" RUST_MIN_STACK=67108864 step $n 3072 "$X" -p semio-s-artifact-process-process3d-model --test process3d_io_sqlite_snapshot;;
  process3d-editor-failed) RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1 step $n 4096 "$X" -p semio-s-artifact-process-process3d-editor --lib the_flat_geometry_domain;;
  process3d-interaction) RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1 step $n 4096 "$X" -p semio-s-artifact-process-process3d-editor --test process3d_interaction_behavior public_cursor_actions;;
  process3d-workshop) RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1 step $n 4096 "$X" -p semio-s-artifact-process-process3d-editor --test process3d_panels_workshop shipped_extension_descriptors;;
esac; done
