#!/bin/zsh
# 🦀️ Direct cargo (repo capacity run needs the b/d cache image link, absent after the 19:04 store loss). Serial rust acceptance gates (one cargo at a time); usage: ./rust-gates-run.sh name...  (names as in the case below). Logs: 🗑️generated/rust-gates-NAME.txt, statuses: 🗑️generated/rust-gates-status.txt
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated; mkdir -p $G
P=$R/✏️s/🔌️plugins/🏭️process; X=$P/🗿️artifacts/🧊️process3d; H=$R/🌎️hub/🧩️compositions/🏭️process; D=$R/🌎️hub/🧩️compositions/🎪️demonstrator
O=$R/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍎️tests-01/📦️packages/🦀️rust
export SEMIO_LANGUAGE=en
step() { local name=$1 mem=$2 dir=$3; shift 3
  ( cd "$dir" && CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER="$T/native-acceptance-rustc.sh" CARGO_TARGET_DIR=$G/native-tests/target CARGO_BUILD_BUILD_DIR=$G/native-tests/build CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off env SEMIO_BUILD_PARALLEL=${GATE_JOBS:-2} "$T/hub-cargo.sh" test --no-fail-fast "$@" ) > $G/rust-gates-$name.txt 2>&1
  echo "$name status=$? $(date +%T)" >> $G/rust-gates-status.txt; }
for n in "$@"; do case $n in
  ext-metal) step $n 3072 "$P/🧩️extensions/🔩️metal" --workspace;;
  ext-wood) step $n 3072 "$P/🧩️extensions/🪵️wood" --workspace;;
  ext-robotic) step $n 3072 "$P/🧩️extensions/🤖️robotic" --workspace;;
  ext-concrete) step $n 3072 "$P/🧩️extensions/🧱️concrete" --workspace;;
  catalog-json-oracle) step $n 1536 "$P/🧩️extensions/🧪️tests/🔬️catalog-json/📦️packages/🦀️rust" --workspace;;
  shared-typed-operations) step $n 3072 "$O" --lib typed_command_full_operation_tests;;
  process3d) RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1 step $n 4096 "$X" --workspace;;
  hub) step $n 4096 "$H/📦️packages/🦀️rust" -p semio-hub-process -p semio-hub-process-viewer-app -p semio-hub-process-editor-app;;
  hub-descriptor) step $n 4096 "$H/🧩️component/📦️packages/🦀️rust" descriptor_is_fresh;;
  demonstrator-descriptor) step $n 4096 "$D/🧩️component/📦️packages/🦀️rust" descriptor_is_fresh;;
esac; done
