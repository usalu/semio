#!/bin/zsh
# Builds the Process hub component for the browser prototype with plain cargo (the `repo run` graph phase does not finish here). The wasm profile and the published artifact path (publish-hub.ts reads $N/target) are outside `repo cargo`, so the build is admitted into the machine-wide ledger through `repo capacity run`; its jobs follow the grant.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; N=$T/🗑️generated/native
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
mkdir -p $N
R=/Users/ueli/Documents/semio
source_root=$R
source_digest=live
if [[ -f "$T/🗑️generated/acceptance-source.json" ]]; then
  source_identity=$(python3 - "$T/🗑️generated/acceptance-source.json" "$R" <<'PY'
import json, re, sys
from pathlib import Path
receipt = json.loads(Path(sys.argv[1]).read_text())
root, digest = receipt["snapshotRoot"], receipt["digest"]
if receipt["consistent"] is not True or receipt["liveRoot"] != sys.argv[2] or root == sys.argv[2] or not Path(root).is_dir() or not re.fullmatch(r"sha256:[a-f0-9]{64}", digest):
    raise SystemExit("Invalid Process acceptance source snapshot")
print(root)
print(digest)
PY
  ) || exit $?
  source_lines=("${(@f)source_identity}")
  source_root=${source_lines[1]}
  source_digest=${source_lines[2]}
fi
case ${1:-process} in
  process)
    W="$source_root/🌎️hub/🧩️compositions/🏭️process/🧩️component/📦️packages/🦀️rust"
    S=$T/🗑️generated/hub-build
    ;;
  process-extension-robotic)
    W="$source_root/✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/🧩️component/📦️packages/🦀️rust"
    S=$T/🗑️generated/robotic-build
    ;;
  *) exit 2 ;;
esac
[[ -f "$W/Cargo.toml" ]] || exit 1
export HUB_CARGO_WORKSPACE="$W" HUB_CARGO_SOURCE_DIGEST="$source_digest"
cd "$R" || exit 1
rc=1
attempts=${HUB_ATTEMPTS:-8}
for i in $(seq 1 "$attempts"); do
  repo capacity run --memory=${HUB_MEMORY:-3072} --cpu=${HUB_CPU:-3} -- "$T/hub-cargo.sh" build --locked --target wasm32-wasip2 --profile wasm-prototype --config 'profile.wasm-prototype.inherits="dev"' --config 'profile.wasm-prototype.opt-level="s"' --config profile.wasm-prototype.codegen-units=16 --config 'profile.wasm-prototype.lto="off"' --config profile.wasm-prototype.incremental=false > "$S.txt" 2>&1; rc=$?
  echo "attempt $i rc=$rc $(date +%T)" >> "$S-attempts.txt"
  cp "$S.txt" "$S-attempt-$i.txt"
  [ $rc -eq 0 ] && grep -q '^    Finished `wasm-prototype`' "$S.txt" && break
  grep -q '^error\[E' "$S.txt" && [ $i -ge ${HUB_ERROR_RETRIES:-4} ] && break
  [ $rc -eq 0 ] && rc=1
  [ "$i" -lt "$attempts" ] && sleep ${HUB_RETRY_SLEEP:-300}
done
echo "exit $rc" > "$S.done"
exit $rc
