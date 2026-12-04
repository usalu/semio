#!/bin/zsh
# Builds the Process hub component for the browser prototype with plain cargo (the `repo run` graph phase does not finish here). The wasm profile and the published artifact path (publish-hub.ts reads $N/target) are outside `repo cargo`, so the build is admitted into the machine-wide ledger through `repo capacity run`; its jobs follow the grant.
T=${0:A:h}
N="$T/🗑️generated/native"
if [[ ${PROCESS_ACCEPTANCE_ISOLATED_TARGET:-0} == 1 ]]; then
  [[ ${PROCESS_ACCEPTANCE_SOURCE_TAG:-} =~ '^[a-z0-9][a-z0-9-]{0,40}$' ]] || exit 2
  N="$T/🗑️generated/native-$PROCESS_ACCEPTANCE_SOURCE_TAG"
fi
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR="$T/🗑️generated/native/build"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
mkdir -p $N
R=${T:h:h:h:h:h:h:h}
source_root=$R
source_digest=live
tag=${PROCESS_ACCEPTANCE_SOURCE_TAG:-}
source_receipt="$T/🗑️generated/acceptance-source.json"
if [[ -n "$tag" ]]; then
  [[ "$tag" =~ '^[a-z0-9][a-z0-9-]{0,40}$' ]] || exit 2
  source_receipt="$T/🗑️generated/acceptance-source-$tag.json"
  [[ -s "$source_receipt" ]] || exit 1
fi
if [[ -f "$source_receipt" ]]; then
  source_identity=$(python3 - "$source_receipt" "$R" <<'PY'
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
  process-extension-wood)
    W="$source_root/✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/🧩️component/📦️packages/🦀️rust"
    S=$T/🗑️generated/wood-build
    ;;
  process-extension-concrete)
    W="$source_root/✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/🧩️component/📦️packages/🦀️rust"
    S=$T/🗑️generated/concrete-build
    ;;
  process-extension-metal)
    W="$source_root/✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/🧩️component/📦️packages/🦀️rust"
    S=$T/🗑️generated/metal-build
    ;;
  *) exit 2 ;;
esac
if [[ -n "$tag" ]]; then S="$S-$tag"; fi
[[ -f "$W/Cargo.toml" ]] || exit 1
build_options=(--locked --target wasm32-wasip2 --profile wasm-prototype
  --config 'profile.wasm-prototype.inherits="dev"' --config 'profile.wasm-prototype.opt-level="s"'
  --config profile.wasm-prototype.codegen-units=16 --config 'profile.wasm-prototype.lto="off"'
  --config profile.wasm-prototype.incremental=false)
export HUB_CARGO_WORKSPACE="$W" HUB_CARGO_SOURCE_DIGEST="$source_digest"
if [[ "${2:-}" == --preflight ]]; then
  repo capacity run --memory=1024 --cpu=1 -- "$T/hub-cargo.sh" preflight "${build_options[@]}"
  exit $?
fi
if [[ "${2:-}" == --preflight-inherited ]]; then
  B=${BUN_BINARY:-$(SEMIO_LANGUAGE=en repo tools exec --light bun -- -p process.execPath)} || exit $?
  "$B" "$T/verify-preflight-grant.ts" || exit $?
  "$T/hub-cargo.sh" preflight "${build_options[@]}"
  exit $?
fi
if [[ "${2:-}" == --build-inherited ]]; then
  case ${1:-} in process-extension-(robotic|wood|concrete|metal)) ;; *) exit 2 ;; esac
  [[ ${PROCESS_ACCEPTANCE_ALL_COMPONENTS:-0} == 1 && ${PROCESS_ACCEPTANCE_ISOLATED_TARGET:-0} == 1 &&
     -n ${PROCESS_ACCEPTANCE_SOURCE_TAG:-} && "$PROCESS_ACCEPTANCE_SOURCE_TAG" == "${V:-}" ]] || exit 2
fi
cd "$R" || exit 1
rc=1
attempts=${HUB_ATTEMPTS:-8}
i=0
scheduler_retry=0
while (( i < attempts )); do
  (( ++i ))
  if [[ "${2:-}" == --build-inherited ]]; then
    B=${BUN_BINARY:-$(SEMIO_LANGUAGE=en repo tools exec --light bun -- -p process.execPath)} || exit $?
    { "$B" "$T/verify-preflight-grant.ts" --extension-build && "$T/hub-cargo.sh" build "${build_options[@]}"; } > "$S.txt" 2>&1; rc=$?
  else
    repo capacity run --memory=${HUB_MEMORY:-3072} --cpu=${HUB_CPU:-3} -- "$T/hub-cargo.sh" build "${build_options[@]}" > "$S.txt" 2>&1; rc=$?
  fi
  echo "attempt $i rc=$rc $(date +%T)" >> "$S-attempts.txt"
  cp "$S.txt" "$S-attempt-$i.txt"
  [ $rc -eq 0 ] && grep -q '^    Finished `wasm-prototype`' "$S.txt" && break
  grep -q '^error\[E' "$S.txt" && [ $i -ge ${HUB_ERROR_RETRIES:-4} ] && break
  [ $rc -eq 0 ] && rc=1
  if (( i == attempts && !scheduler_retry )) &&
      repo tools exec --light python3 -- "$T/process-build-failure.py" "$S.txt" "$source_digest" "$rc" --check-scheduler-loss; then
    scheduler_retry=1
    (( ++attempts ))
    echo "resubmit after scheduler runner loss on $source_digest" >> "$S-attempts.txt"
    sleep ${HUB_SCHEDULER_RETRY_SLEEP:-15}
    continue
  fi
  [ "$i" -lt "$attempts" ] && sleep ${HUB_RETRY_SLEEP:-300}
done
if (( rc != 0 )); then
  if python3 "$T/process-build-failure.py" "$S.txt" "$source_digest" "$rc" > "$S-failure.json"; then
    cat "$S-failure.json" >&2
  fi
fi
echo "exit $rc" > "$S.done"
exit $rc
