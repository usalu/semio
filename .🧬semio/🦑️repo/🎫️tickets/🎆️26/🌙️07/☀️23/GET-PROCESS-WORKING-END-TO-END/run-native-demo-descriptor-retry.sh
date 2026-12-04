#!/bin/zsh
# 🎪️ Waits for the existing native chain, then reruns only Demonstrator descriptor verification.
T=${0:A:h}
G="$T/🗑️generated"
V=${V:-demo-descriptor-retry-$$}
[[ "$V" =~ '^[A-Za-z0-9][A-Za-z0-9._-]{0,60}$' ]] || exit 2
[[ ! -e "$G/$V.status" && ! -e "$G/$V" ]] || exit 2
(setopt NO_CLOBBER; print -r -- $$ > "$G/$V.claim") 2>/dev/null || exit 2
phase=waiting
trap 'rc=$?; printf "%s status=%s\n" "$phase" "$rc" > "$G/$V.status"' EXIT
for prerequisite in d1202-native-hub-lld d1202-native-archive-pages-funded d1202-native-archive-stall-funded d1202-native-archive-census-recheck d1202-native-process3d-cut7; do
  until [[ -s "$G/$prerequisite.status" ]]; do sleep 8; done
done
phase=descriptor
unset SEMIO_HOST_CAPACITY
export SEMIO_LANGUAGE=en RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1
export CARGO_BUILD_RUSTC_WRAPPER="$T/native-demo-descriptor-rustc.py"
export SEMIO_SCHEDULER_DIRECTORY="$G/native-acceptance-scheduler"
DESCRIPTOR_RUN="$V" repo capacity run --memory=${DEMO_DESCRIPTOR_MEMORY:-3072} --cpu=1 -- "$T/regen-descriptors.sh" demonstrator > "$G/$V.log" 2>&1 || exit $?
phase=complete
