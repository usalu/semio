#!/usr/bin/env bash
cd "$(git rev-parse --show-toplevel)" || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated"; mkdir -p "$G"
export SEMIO_COMPILER_PARALLELISM=1 SEMIO_LANGUAGE=en RUST_BACKTRACE=1
ALL=(); while IFS= read -r l; do [ -n "$l" ] && ALL+=("$l"); done < "$T/norm-workspace-members.txt"
n=0
try(){
  local pk=() p; for p in "$@"; do pk+=(-p "$p"); done
  n=$((n+1)); local tag="ws-$n"
  repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --no-fail-fast --offline --locked --manifest-path "✏️s/🔌️plugins/📕️norm/Cargo.toml" "${pk[@]}" > "$G/$tag.out" 2> "$G/$tag.err"
  local rc=$?
  if [ $rc -eq 1 ] && grep -q "Native Cargo owner preparation failed" "$G/$tag.err"; then
    if [ $# -gt 1 ]; then local h=$(($#/2)); try "${@:1:$h}"; try "${@:$((h+1))}"; else echo "$1 INFRA-BLOCKED" >> "$G/ws.status"; fi
  else echo "[$*] rc=$rc log=$tag" >> "$G/ws.status"; fi
}
try "${ALL[@]}"
echo done >> "$G/ws.status"
