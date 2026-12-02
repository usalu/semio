#!/bin/zsh
# 🚥️ Reads the guarded command's terminal status even when zsh records a stopped job first.
wait_for_terminal() {
  local runner_pid=$1 result_file=$2
  while [[ ! -s "$result_file" ]] && kill -0 "$runner_pid" 2>/dev/null; do sleep 0.25; done
  wait "$runner_pid" 2>/dev/null || true
  if [[ ! -s "$result_file" ]]; then
    print -u2 -- "Guarded command supervisor exited before writing terminal status"
    return 125
  fi
  return "$(<"$result_file")"
}
