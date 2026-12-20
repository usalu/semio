#!/bin/zsh
set -euo pipefail

ticket_dir=${0:A:h}
repo_root=${ticket_dir%%/.🧬semio/*}
test -f "$repo_root/🌎️hub/Cargo.toml"
output_root="$ticket_dir/🗑️generated/native-components"
mkdir -p "$output_root"
output_dir=$(mktemp -d "$output_root/attempt.XXXXXX")
print -r -- "Cargo records and diagnostics: $output_dir"

export CARGO_DIR="$repo_root/🌎️hub"
export CARGO_BUILD_JOBS=1 SLOTS=1 MIN_DISK_GIB=18 ABORT_DISK_GIB=14
export CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=package
export CARGO_ENCODED_RUSTFLAGS=$'-Z\x1fthreads=1\x1f-Z\x1fshare-generics=y\x1f-C\x1flink-arg=--max-memory=536870912\x1f-C\x1flink-arg=-zstack-size=8388608'
fast_codegen=()
if [[ ${XLSX_NATIVE_FAST_CODEGEN:-0} == 1 ]]; then
  for package in semio-hub-stdio-xlsx-apps semio-plugin-actor-input-wire semio-plugin-actor-input-decoder; do
    fast_codegen+=(--config "profile.wasm-prototype.package.$package.opt-level=0")
  done
fi

components=(semio-hub-stdio-office-xlsx-prototype-component semio-hub-stdio-component)
if [[ ${XLSX_ONLY_OFFICE:-0} == 1 ]]; then
  components=(semio-hub-stdio-office-xlsx-prototype-component)
fi

for component in "${components[@]}"; do
  print -r -- "Building $component in the guarded native lane."
  "$ticket_dir/rust-cargo.sh" build --locked --offline --lib --target wasm32-wasip2 --profile wasm-prototype -p "$component" \
    --config 'profile.wasm-prototype.inherits="dev"' \
    --config 'profile.wasm-prototype.opt-level="s"' \
    --config 'profile.wasm-prototype.codegen-units=16' \
    --config 'profile.wasm-prototype.lto="off"' \
    --config 'profile.wasm-prototype.incremental=false' \
    --config 'profile.wasm-prototype.debug=0' \
    --config 'profile.wasm-prototype.strip="symbols"' \
    "${fast_codegen[@]}" \
    --message-format=json-render-diagnostics > "$output_dir/$component.jsonl" 2> "$output_dir/$component.stderr.log" || {
      code=$?
      tail -n 35 "$output_dir/$component.stderr.log" >&2
      retry=${XLSX_OFFICE_COMPILE_RETRY_FILE:-}
      if [[ -n $retry ]]; then
        print -r -- "Keeping the Office build reservation after compiler exit $code."
        for probe in {1..120}; do
          if [[ -f $retry ]]; then
            unlink "$retry"
            exec zsh "$ticket_dir/native-components.sh"
          fi
          sleep 5
        done
      fi
      exit "$code"
    }
  unset CAPACITY_QUEUED_SINCE
  artifact="$repo_root/.cache/b/tmp/xlsx-e2e/target/wasm32-wasip2/wasm-prototype/${component//-/_}.wasm"
  SEMIO_HOST_CAPACITY=off repo tools exec --light bun -- "$ticket_dir/verify-native-component.mjs" \
    "$component" "$artifact" "$output_dir/$component.jsonl" | tee "$output_dir/$component.receipt.log"
  print -r -- "$artifact"
done

if [[ ${XLSX_ONLY_OFFICE:-0} == 1 && ${XLSX_OFFICE_BUILD_ONLY:-0} != 1 ]]; then
  exec zsh "$ticket_dir/xlsx-office-refresh.sh" "$artifact"
fi
