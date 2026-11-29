#!/bin/zsh
# ⛓️ Several scripts of this folder one after the other inside the grant of its caller: seq.sh <script> <args…> -- <script> <args…> …
source "${0:A:h}/env.sh"
cmd=()
for x in "$@" --; do
  if [[ "$x" == -- ]]; then [[ ${#cmd} -gt 0 ]] && zsh "$FB/${cmd[1]}" "${cmd[@]:1}"; cmd=(); else cmd+=("$x"); fi
done
