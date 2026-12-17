#!/bin/zsh
# 🔨️ Native fallback of hub-build.sh for a broken repo dependency layer: plain cargo (no repo wrapper, no capacity grant), same wasm profile and target path; usage: [HUB_CPU=3] ./hub-native.sh [process|process-extension-robotic|...]
T=${0:A:h}
N="$T/🗑️generated/native"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR="$T/🗑️generated/native/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
export SEMIO_BUILD_PARALLEL=${HUB_CPU:-3}
mkdir -p $N
R=${T:h:h:h:h:h:h:h}
case ${1:-process} in
  process) W="$R/🌎️hub/🧩️compositions/🏭️process/🧩️component/📦️packages/🦀️rust" ;;
  process-extension-robotic) W="$R/✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/🧩️component/📦️packages/🦀️rust" ;;
  process-extension-wood) W="$R/✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/🧩️component/📦️packages/🦀️rust" ;;
  process-extension-concrete) W="$R/✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/🧩️component/📦️packages/🦀️rust" ;;
  process-extension-metal) W="$R/✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/🧩️component/📦️packages/🦀️rust" ;;
  *) exit 2 ;;
esac
export HUB_CARGO_WORKSPACE="$W" HUB_CARGO_SOURCE_DIGEST=live
cd "$R" || exit 1
exec "$T/hub-cargo.sh" build --locked --target wasm32-wasip2 --profile wasm-prototype \
  --config 'profile.wasm-prototype.inherits="dev"' --config 'profile.wasm-prototype.opt-level="s"' \
  --config profile.wasm-prototype.codegen-units=16 --config 'profile.wasm-prototype.lto="off"' \
  --config profile.wasm-prototype.incremental=false
