#!/bin/zsh
# The bare cargo for the one build that cannot go through `repo cargo`; the jobs it may use are the grant it runs under (`repo capacity run` hands them over as SEMIO_BUILD_PARALLEL).
export CARGO_BUILD_JOBS=${SEMIO_BUILD_PARALLEL:-3}
if [ "$1" = build ]; then
  shift
  cd "${HUB_CARGO_WORKSPACE:-$PWD}" || exit $?
  case "$PWD" in
    */🏭️process/🧩️component/📦️packages/🦀️rust) base=semio_hub_process_component ;;
    */🤖️robotic/🧩️component/📦️packages/🦀️rust) base=semio_s_plugin_process_robotic_component ;;
    *) exit 2 ;;
  esac
  target="$CARGO_TARGET_DIR/wasm32-wasip2/wasm-prototype"
  mkdir -p "$target" || exit $?
  pending=$(mktemp "$target/$base.start.XXXXXX") || exit $?
  trap 'rm -f -- "$pending"' EXIT
  source_digest=${HUB_CARGO_SOURCE_DIGEST:-live}
  print -r -- "$source_digest" > "$pending" || exit $?
  "$HOME/.cargo/bin/cargo" rustc --lib "$@" -- -Z "threads=$CARGO_BUILD_JOBS" -C strip=symbols -C "link-arg=--threads=$CARGO_BUILD_JOBS" || exit $?
  wasm="$target/$base.wasm"
  [[ -s "$wasm" ]] || exit 1
  if [[ "$wasm" -nt "$pending" ]]; then
    mv -f -- "$pending" "$wasm.build-start" || exit $?
  fi
  [[ -f "$wasm.build-start" && "$wasm" -nt "$wasm.build-start" && $(<"$wasm.build-start") == "$source_digest" ]] || exit 1
  exit 0
fi
exec "$HOME/.cargo/bin/cargo" "$@"
