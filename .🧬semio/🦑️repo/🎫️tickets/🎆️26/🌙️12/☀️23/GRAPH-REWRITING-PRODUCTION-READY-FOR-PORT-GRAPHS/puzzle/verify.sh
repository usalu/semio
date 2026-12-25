#!/bin/sh
# 🧪️ Builds and tests the Puzzle 2D and 5D rewrite adapters and editor ports. Run as: sh one-cargo.sh sh puzzle/verify.sh [adapter2d|editor2d|editor5d ...]; the adapter batch checks first and tests what compiled.
ticket=$(cd "$(dirname "$0")/.." && pwd)
root=$ticket
while [ ! -d "$root/✏️s" ]; do root=$(dirname "$root"); done
out="$ticket/🗑️generated/puzzle"
mkdir -p "$out"
export SEMIO_LANGUAGE=en
puzzle="$root/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts"
run() {
  name=$1; manifest=$2; shift 2
  verb=$1; shift
  echo "== $name $(date +%T)"
  (cd "$root" && repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$verb" --manifest-path "$manifest" "$@") > "$out/$name.log" 2>&1
  status=$?
  echo "== $name exit $status $(date +%T)"
  grep -E "^(error|test result)|panicked|FAILED" "$out/$name.log" | head -20
  return $status
}
batch() {
  name=$1; manifest=$2; package=$3
  run "check-$name" "$manifest" check -p "$package" --all-targets && run "$name" "$manifest" test -p "$package"
}
for step in ${*:-adapter2d}; do
  case $step in
    adapter2d)
      batch adapter2d "$puzzle/◻️2d/Cargo.toml" semio-s-artifact-puzzle-2d-rewriting
      batch adapter5d "$puzzle/🖐️5d/Cargo.toml" semio-s-artifact-puzzle-5d-rewriting
      ;;
    editor2d) run editor2d "$puzzle/◻️2d/Cargo.toml" test -p semio-s-artifact-puzzle-2d-unit-tests --lib rewrite_port ;;
    editor5d) run editor5d "$puzzle/🖐️5d/Cargo.toml" test -p semio-s-artifact-puzzle-5d-v1-unit-tests --lib rewrite_in ;;
  esac
done
