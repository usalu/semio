#!/usr/bin/env bash
signed_digest_valid() { [[ "$1" =~ ^[a-f0-9]{64}$ ]]; }
signed_find_cut() {
  local digest="$1" base; shift
  signed_digest_valid "$digest" || return 1
  for base in "$@"; do if [ -d "$base/${digest:0:12}" ]; then printf "%s\n" "$base/${digest:0:12}"; return 0; fi; done
  return 1
}
signed_accept_digest() {
  local pinned="$1" observed="$2"
  signed_digest_valid "$observed" || return 1
  [ -z "$pinned" ] || { signed_digest_valid "$pinned" && [ "$pinned" = "$observed" ]; } || return 1
  printf "%s\n" "$observed"
}
signed_attempt_digest() {
  local line found="" count=0
  while IFS= read -r line; do
    case "$line" in cut\ *) found="${line#cut }"; count=$((count+1));; esac
  done <<< "$1"
  [ "$count" -eq 1 ] && signed_digest_valid "$found" || return 1
  printf "%s\n" "$found"
}

signed_attempt_supervisor_log() {
  local line found="" count=0 owned directory="$2"
  while IFS= read -r line; do
    case "$line" in supervisor-log\ *) found="${line#supervisor-log }"; count=$((count+1));; esac
  done <<< "$1"
  [ "$count" -eq 1 ] && [ -f "$found" ] && [ ! -L "$found" ] || return 1
  owned="${found#"$directory/"}"
  case "$owned" in */*) return 1;; retained-signed-exact.*|retained-signed-exact-*.log) printf '%s\n' "$found";; *) return 1;; esac
}

signed_supervisor_hub_log() {
  local log="$1" directory="$2" hub owned
  [ -f "$log" ] && [ ! -L "$log" ] || return 1
  hub="$(sed -n 's/^\[supervisor\] Hub log //p' "$log")"
  owned="${hub#"$directory/"}"
  [[ "$owned" =~ ^supervisor-[0-9]+-[0-9]+-hub\.log$ ]] && [ -f "$hub" ] && [ ! -L "$hub" ] || return 1
  printf '%s\n' "$hub"
}
signed_retry_disposition() {
  local status="$1" log="$2" directory="$3" hub
  case "$status" in
    0)
      if [ -f "$log" ] && grep -Fqx '[supervisor] signed acceptance passed' "$log"; then
        printf '%s\n' passed
      else
        printf '%s\n' failed
      fi
      return;;
    130|143) printf '%s\n' cancelled; return;;
  esac
  if [ -f "$log" ]; then
    if grep -Fqx -e '[supervisor] Hub ready' -e '[supervisor] signed acceptance passed' "$log"; then
      printf '%s\n' failed
      return
    fi
    if hub="$(signed_supervisor_hub_log "$log" "$directory")" &&
      grep -qE '^error\[E[0-9]+\]|could not compile' "$hub"; then
      printf '%s\n' compile-failed
      return
    fi
  fi
  printf '%s\n' retry
}
