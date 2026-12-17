#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# 🐕️ Root-level liveness watchdog of a fleet worker (macOS and Linux). Dependency-free: /bin/sh and tools of /bin, /usr/bin, /sbin, /usr/sbin that never read a user mount.
# 🧭️ Usage: sh watchdog.sh tick | evidence | probes | decide <at> <uptime> <failed 0|1>
#   tick      one pass: bounded probes, the decision, its action (run by launchd or the systemd timer every intervalSeconds);
#   evidence  capture the evidence now (also what a failed episode does first);
#   probes    print the ids of the failed probes (debugging);
#   decide    the decision alone, state in $WATCHDOG_STATE_FILE (the language-agnostic tests drive it).
# The numbers, probes, paths and texts are read from policy.json next to this file (declared once: see ../🧬️schema/🔣️.json), the machine facts from watchdog.conf (home, worktree, state, sshPort).
# The decision is the same as decideWatchdogV1 (../🟦️.ts) and Get-WatchdogDecision (./🔵️.ps1): ../🧪️tests/🔣️.json holds the steps all three answer alike.
PATH=/usr/bin:/bin:/usr/sbin:/sbin:/usr/local/bin
export PATH
HERE=$(cd "$(dirname "$0")" && pwd)
POLICY=${WATCHDOG_POLICY:-$HERE/policy.json}
CONF=${WATCHDOG_CONF:-$HERE/watchdog.conf}
case $(uname -s) in Darwin) PLATFORM=macos; TRUE=/usr/bin/true ;; *) PLATFORM=linux; TRUE=/bin/true ;; esac

# 📖️ A string or number of policy.json by its unique key (one key per line).
policy_value() { LC_ALL=C awk -v key="\"$1\"" '{ i = index($0, key); if (i) { s = substr($0, i + length(key)); sub(/^[ \t]*:[ \t]*/, "", s); if (substr(s, 1, 1) == "\"") { s = substr(s, 2); sub(/".*/, "", s) } else sub(/[^0-9].*/, "", s); print s; exit } }' "$POLICY" 2>/dev/null; }
# 📖️ A value of watchdog.conf.
conf_value() { [ -f "$CONF" ] || return 0; LC_ALL=C awk -F= -v key="$1" '$1 == key { sub(/^[^=]*=/, ""); sub(/\r$/, ""); print; exit }' "$CONF"; }
now() { date +%s; }
uptime_seconds() {
  if [ "$PLATFORM" = macos ]; then
    boot=$(sysctl -n kern.boottime 2>/dev/null | sed -n 's/.*sec = \([0-9]*\).*/\1/p')
    [ -n "$boot" ] && echo $(($(now) - boot)) || echo 0
  else cut -d. -f1 /proc/uptime 2>/dev/null || echo 0; fi
}
load_policy() {
  for key in intervalSeconds probeTimeoutSeconds failureThreshold windowSeconds graceSeconds bootGraceSeconds maxReboots rebootWindowSeconds commandSeconds evidenceKeep evidenceMaxBytes logMaxBytes; do eval "L_$key=\$(policy_value $key)"; done
  PROBES=$(LC_ALL=C awk '/"probes"/ { gsub(/.*\[|\].*|"|,/, ""); print; exit }' "$POLICY")
  STATE=${WATCHDOG_STATE_DIR:-$(policy_value "${PLATFORM}State")}
  EVIDENCE=${WATCHDOG_EVIDENCE_DIR:-$(policy_value "${PLATFORM}Evidence")}
  STATE_FILE=${WATCHDOG_STATE_FILE:-$STATE/state}
}

# 📜️ The state of the decision: failures, since, stage, stageAt and reboots as key=value lines.
state_load() {
  failures=0; since=0; stage=ok; stage_at=0; reboots=""
  [ -f "$STATE_FILE" ] || return 0
  while IFS='=' read -r k v; do
    case $k in failures) failures=$v ;; since) since=$v ;; stage) stage=$v ;; stageAt) stage_at=$v ;; reboots) reboots=$v ;; esac
  done < "$STATE_FILE"
  case "$failures$since$stage_at${reboots:-0}" in *[!0-9\ ]*) failures=0; since=0; stage=ok; stage_at=0; reboots="" ;; esac
  case $stage in ok|evidence|detach|held) ;; *) stage=ok ;; esac
}
state_save() {
  mkdir -p "$(dirname "$STATE_FILE")"
  printf 'failures=%s\nsince=%s\nstage=%s\nstageAt=%s\nreboots=%s\n' "$failures" "$since" "$stage" "$stage_at" "$reboots" > "$STATE_FILE.new" && mv "$STATE_FILE.new" "$STATE_FILE"
}
# ⚖️ The decision of one tick: sets action to none, evidence, detach, reboot or rate-limited and moves the state.
decide() {
  at=$1; up=$2; bad=$3; kept=""; count=0; action=none
  for t in $reboots; do
    if [ $((at - t)) -lt "$L_rebootWindowSeconds" ]; then kept="$kept $t"; count=$((count + 1)); fi
  done
  kept=${kept# }
  if [ "$up" -lt "$L_bootGraceSeconds" ] || [ "$bad" = 0 ]; then failures=0; since=0; stage=ok; stage_at=0; reboots=$kept; return 0; fi
  [ "$failures" -gt 0 ] || since=$at
  failures=$((failures + 1)); reboots=$kept
  case $stage in
    ok) if [ "$failures" -ge "$L_failureThreshold" ] && [ $((at - since)) -ge "$L_windowSeconds" ]; then action=evidence; stage=evidence; stage_at=$at; fi ;;
    evidence) action=detach; stage=detach; stage_at=$at ;;
    *)
      if [ "$stage" = detach ] && [ $((at - stage_at)) -lt "$L_graceSeconds" ]; then return 0; fi
      if [ "$count" -lt "$L_maxReboots" ]; then action=reboot; stage=detach; stage_at=$at; reboots="${kept:+$kept }$at"
      elif [ "$stage" = detach ]; then action=rate-limited; stage=held; stage_at=$at; fi ;;
  esac
}

# ⏱️ Runs a command with a hard time limit and its output in a file; a command that does not end is killed and not waited for (it may sit in an uninterruptible state). Returns 124 on timeout.
bounded() {
  limit=$1; out=$2; shift 2
  "$@" > "$out" 2>&1 < /dev/null &
  child=$!
  waited=0
  while kill -0 "$child" 2>/dev/null; do
    if [ "$waited" -ge "$limit" ]; then kill -9 "$child" 2>/dev/null; return 124; fi
    sleep 1; waited=$((waited + 1))
  done
  wait "$child"
}

probe_exec() { "$TRUE"; }
probe_home() { [ -n "$C_home" ] && ls -ld "$C_home" > /dev/null; }
probe_worktree() { [ -n "$C_worktree" ] && ls -ld "$C_worktree" > /dev/null; }
probe_state() {
  [ -n "$C_state" ] && [ -d "$C_state" ] || return 1
  file=$C_state/.watchdog-probe.$$
  printf x > "$file" && { sync -d "$file" 2>/dev/null || sync; } && rm -f "$file" && [ ! -e "$file" ]
}
probe_ssh() {
  [ -n "$C_sshPort" ] || return 1
  if command -v nc > /dev/null 2>&1; then banner=$(sleep 2 | nc -w 5 localhost "$C_sshPort" 2>/dev/null | head -n 1)
  elif command -v bash > /dev/null 2>&1; then banner=$(bash -c "exec 3<>/dev/tcp/localhost/$C_sshPort; sleep 2 & head -n 1 <&3" 2>/dev/null)
  else return 77; fi
  case $banner in SSH-*) return 0 ;; esac
  return 1
}

# 🩺️ Runs every declared probe in a child of its own, all at once, with probeTimeoutSeconds as the hard limit, and prints the ids of those that failed. A probe other than exec counts only after it succeeded once on this machine (a marker in the state directory), so a machine without sshd or without its worktree is never rebooted for it.
run_probes() {
  C_home=$(conf_value home); C_worktree=$(conf_value worktree); C_state=$(conf_value state); C_sshPort=$(conf_value sshPort)
  run=$STATE/run.$$; rm -rf "$run"; mkdir -p "$run"
  pids=""
  for id in $PROBES; do ( "probe_$id" > /dev/null 2>&1; echo $? > "$run/$id.rc" ) & pids="$pids $!"; done
  waited=0
  while [ "$waited" -lt "$L_probeTimeoutSeconds" ]; do
    pending=0
    for id in $PROBES; do [ -f "$run/$id.rc" ] || pending=1; done
    [ "$pending" = 1 ] || break
    sleep 1; waited=$((waited + 1))
  done
  kill -9 $pids 2>/dev/null
  failed=""
  for id in $PROBES; do
    code=$(cat "$run/$id.rc" 2>/dev/null); code=${code:-124}
    if [ "$code" = 0 ]; then : > "$STATE/seen.$id"
    elif [ "$code" != 77 ] && { [ "$id" = exec ] || [ -f "$STATE/seen.$id" ]; }; then failed="$failed $id"; fi
  done
  rm -rf "$run"
  echo "${failed# }"
}

log_line() {
  mkdir -p "$EVIDENCE"
  log=$EVIDENCE/decisions.log
  if [ -f "$log" ] && [ "$(wc -c < "$log")" -gt "$L_logMaxBytes" ]; then mv "$log" "$log.1"; fi
  printf '%s %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" >> "$log"
}
# 🔔️ The English and German text of an action in one line.
action_text() {
  key=$1; shift
  for language in en de; do
    text=$(policy_value "$language$key")
    text=$(printf '%s' "$text" | sed -e "s|{seconds}|${at_seconds:-0}|" -e "s|{directory}|$EVIDENCE|" -e "s|{count}|$L_maxReboots|" -e "s|{hours}|$((L_rebootWindowSeconds / 3600))|")
    line="${line:+$line / }$text"
  done
  printf '%s' "$line"; line=""
}

grab() { name=$1; shift; bounded "$L_commandSeconds" "$capture/$name.txt" "$@"; head -c "$L_evidenceMaxBytes" "$capture/$name.txt" > "$capture/$name.cut" 2>/dev/null && mv "$capture/$name.cut" "$capture/$name.txt"; }
# 🧾️ Captures the diagnostics of a wedged machine into a new directory below the evidence directory and keeps the newest evidenceKeep of them.
capture_evidence() {
  mkdir -p "$EVIDENCE"
  capture=$EVIDENCE/$(date -u +%Y%m%dT%H%M%SZ)-$1
  mkdir -p "$capture"
  grab uptime uptime
  grab mount mount
  grab df df -k
  if [ "$PLATFORM" = macos ]; then
    grab ps ps -axo pid,ppid,stat,wchan,etime,command
    grab vm_stat vm_stat
    grab swap sysctl vm.swapusage
    grab pmset pmset -g
    grab top top -l 1 -n 25 -o mem
    grab log log show --last 3m --style compact
    for pid in $(ps -axo pid=,stat= 2>/dev/null | awk '$2 ~ /^U/ { print $1 }' | head -n 3); do grab "sample-$pid" sample "$pid" 1; done
  else
    grab ps ps -eo pid,ppid,stat,wchan:32,etime,args
    grab dmesg sh -c 'dmesg | tail -n 300'
    grab journal journalctl -n 300 --no-pager
    grab free free -m
    grab pressure sh -c 'cat /proc/loadavg /proc/pressure/io /proc/pressure/memory'
    grab loop losetup -a
    for pid in $(ps -eo pid=,stat= 2>/dev/null | awk '$2 ~ /^D/ { print $1 }' | head -n 5); do grab "stack-$pid" cat "/proc/$pid/stack" "/proc/$pid/wchan"; done
  fi
  excess=$(($(ls -1d "$EVIDENCE"/2* 2>/dev/null | wc -l) - L_evidenceKeep))
  if [ "$excess" -gt 0 ]; then ls -1d "$EVIDENCE"/2* | sort | head -n "$excess" | while IFS= read -r old; do rm -rf "$old"; done; fi
}
# 🔁️ Reboots: the polite way first, the forced one when the machine does not go down.
reboot_now() {
  if [ "$PLATFORM" = macos ]; then /sbin/shutdown -r now > /dev/null 2>&1 &
  else { systemctl reboot --force > /dev/null 2>&1 || reboot -f > /dev/null 2>&1; } & fi
  sleep $((L_commandSeconds * 3))
  if [ "$PLATFORM" = macos ]; then /sbin/reboot -q; else reboot -f; fi
}

tick() {
  mkdir -p "$STATE" "$EVIDENCE"
  at=$(now); up=$(uptime_seconds)
  failed_ids=$(run_probes); bad=0
  [ -z "$failed_ids" ] || bad=1
  state_load
  decide "$at" "$up" "$bad"
  state_save
  echo "$at" > "$STATE/heartbeat"
  [ "$bad" = 0 ] || log_line "failed probes: $failed_ids (failures $failures, action $action)"
  at_seconds=$((at - since))
  case $action in
    evidence) log_line "$(action_text Evidence)"; capture_evidence evidence ;;
    detach) log_line "$(action_text Detach)"; capture_evidence detach ;;
    rate-limited) log_line "$(action_text RateLimited)"; capture_evidence rate-limited ;;
    reboot) log_line "$(action_text Reboot)"; capture_evidence reboot; reboot_now ;;
  esac
}

load_policy
[ -r "$POLICY" ] && [ -n "$L_intervalSeconds" ] && [ -n "$L_failureThreshold" ] || { echo "watchdog: policy $POLICY is unreadable or incomplete, nothing is judged" >&2; exit 2; }
case ${1:-tick} in
  tick) tick ;;
  evidence) capture_evidence manual; echo "$capture" ;;
  probes) mkdir -p "$STATE"; run_probes ;;
  decide) state_load; decide "$2" "$3" "$4"; state_save; echo "$action" ;;
  *) echo "usage: watchdog.sh tick | evidence | probes | decide <at> <uptime> <failed 0|1>" >&2; exit 2 ;;
esac
