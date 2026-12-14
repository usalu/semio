#!/bin/zsh
# 🪜️ Several steps of this folder inside one grant, one after the other: step.sh <script> <args…> [-- <script> <args…>]… runs each step with zsh and prints its output under its name.
d="${0:A:h}"; cmd=()
for w in "$@" --; do
  if [[ "$w" == -- ]]; then (( $#cmd )) && { echo "#### ${cmd[*]}"; zsh "$d/$cmd[1]" "${(@)cmd[2,-1]}"; }; cmd=(); else cmd+=("$w"); fi
done
