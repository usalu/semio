#!/bin/zsh
# The bare cargo for the one build that cannot go through `repo cargo`; the jobs it may use are the grant it runs under (`repo capacity run` hands them over as SEMIO_BUILD_PARALLEL).
export CARGO_BUILD_JOBS=${SEMIO_BUILD_PARALLEL:-3}
T=${0:A:h}
graph_receipt() {
  tag=${PROCESS_ACCEPTANCE_SOURCE_TAG:-}
  [[ "$tag" =~ '^[a-z0-9][a-z0-9-]{0,40}$' ]] || return 2
  case "$PWD" in
    */🏭️process/🧩️component/📦️packages/🦀️rust) lane=process ;;
    */🤖️robotic/🧩️component/📦️packages/🦀️rust) lane=process-extension-robotic ;;
    */🪵️wood/🧩️component/📦️packages/🦀️rust) lane=process-extension-wood ;;
    */🧱️concrete/🧩️component/📦️packages/🦀️rust) lane=process-extension-concrete ;;
    */🔩️metal/🧩️component/📦️packages/🦀️rust) lane=process-extension-metal ;;
    *) return 2 ;;
  esac
  graph="$T/🗑️generated/$tag-locked-unit-graph-$lane.json"
  local workspace=$PWD
  (cd "$T" && repo tools exec --light python -- -B "$T/locked-wasi-receipt.py" "$1" "$lane" "$graph" "$workspace" "${HUB_CARGO_SOURCE_DIGEST:-}" "${@:2}")
}
if [ "$1" = preflight ]; then
  shift
  cd "${HUB_CARGO_WORKSPACE:-$PWD}" || exit $?
  if [[ -z ${PROCESS_ACCEPTANCE_SOURCE_TAG:-} ]]; then
    exec "$HOME/.cargo/bin/cargo" rustc --lib -Z unstable-options --unit-graph "$@" >/dev/null
  fi
  graph_receipt check "$@" || graph_receipt publish "$@"
  exit $?
fi
if [ "$1" = build ]; then
  shift
  cd "${HUB_CARGO_WORKSPACE:-$PWD}" || exit $?
  case "$PWD" in
    */🏭️process/🧩️component/📦️packages/🦀️rust) base=semio_hub_process_component ;;
    */🤖️robotic/🧩️component/📦️packages/🦀️rust) base=semio_s_plugin_process_robotic_component ;;
    */🪵️wood/🧩️component/📦️packages/🦀️rust) base=semio_s_plugin_process_wood_component ;;
    */🧱️concrete/🧩️component/📦️packages/🦀️rust) base=semio_s_plugin_process_concrete_component ;;
    */🔩️metal/🧩️component/📦️packages/🦀️rust) base=semio_s_plugin_process_metal_component ;;
    *) exit 2 ;;
  esac
  target="$CARGO_TARGET_DIR/wasm32-wasip2/wasm-prototype"
  mkdir -p "$target" || exit $?
  pending=$(mktemp "$target/$base.start.XXXXXX") || exit $?
  trap 'rm -f -- "$pending"' EXIT
  source_digest=${HUB_CARGO_SOURCE_DIGEST:-live}
  print -r -- "$source_digest" > "$pending" || exit $?
  source_cfg=()
  if [[ -n ${PROCESS_ACCEPTANCE_SOURCE_TAG:-} ]]; then
    [[ "$source_digest" =~ '^sha256:[0-9a-f]{64}$' ]] || exit 2
    graph_receipt check "$@" || graph_receipt publish "$@" || exit $?
    source_cfg=(--cfg "process_acceptance_source=\"$source_digest\"")
  fi
  "$HOME/.cargo/bin/cargo" rustc --lib "$@" -- -Z "threads=$CARGO_BUILD_JOBS" -C strip=symbols -C "link-arg=--threads=$CARGO_BUILD_JOBS" "${source_cfg[@]}" || exit $?
  wasm="$target/$base.wasm"
  [[ -s "$wasm" ]] || exit 1
  if [[ "$wasm" -nt "$pending" ]]; then
    mv -f -- "$pending" "$wasm.build-start" || exit $?
  fi
  [[ -f "$wasm.build-start" && "$wasm" -nt "$wasm.build-start" && $(<"$wasm.build-start") == "$source_digest" ]] || exit 1
  exit 0
fi
exec "$HOME/.cargo/bin/cargo" "$@"
