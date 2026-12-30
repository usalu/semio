#!/bin/sh
# swap-daemon.sh check <new binary> | install <new binary> | back <folder>: puts another replica daemon in place while the sync stays off. For a person: it stops the service of this Mac for a moment. Never switches the sync on, never ends a process by force itself, keeps every file it replaces.
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_DOWNLOADS=off
set -eu
L=${SWAP_ROOT:-/Users/ueli/Documents/semio}; E=${SWAP_ENTRY:-"$HOME/Library/Application Support/semio/fleet/entry"}
P=${SWAP_PLIST:-"$HOME/Library/LaunchAgents/tech.semio.fleet.replica.plist"}; C=${SWAP_LAUNCHCTL:-launchctl}; W=${SWAP_SECONDS:-120}
F=$L/.cache/f; N=$E/native; D=gui/$(id -u); S=tech.semio.fleet.replica
BOOT='boot.mjs boot.sh boot.ps1 boot.prev.mjs entry.json worktree'; M='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs'
STATE='state.ckp state.ckp.prev state.wal state.wal.prev'; BIN='repo repo.digest gate.json build.json'
fail(){ echo "stopped: $1" >&2; exit 1; }
sum(){ shasum -a 256 "$1" | cut -d' ' -f1; }
off(){ [ -f "$F/sync.json" ] && grep -Eq '"enabled": *false' "$F/sync.json"; }
holder(){ [ -f "$F/daemon.lock" ] && sed -n 's/.*"pid": *\([0-9][0-9]*\).*/\1/p' "$F/daemon.lock"; }
daemon(){ p=$(holder) || return 1; [ -n "$p" ] && ps -p "$p" -o command= 2>/dev/null | grep -q 'replica run' && echo "$p"; }
bootof(){ sed -n 's/.*"bootVersion": *\([0-9][0-9]*\).*/\1/p' "$E/entry.json" 2>/dev/null | head -1; }
settled(){ [ -f "$L/$M" ] && [ -f "$E/entry.json" ] || return 0; a=$(sed -n 's/^export const bootVersionV1=\([0-9][0-9]*\);.*/\1/p' "$L/$M"); b=$(bootof); [ -n "$a" ] && [ -n "$b" ] || fail "the version of the boot program cannot be read"
 [ "$a" -le "$b" ] || fail "boot program $a of the worktree is not installed yet (installed: $b). The service takes it over by itself and restarts the daemon; try again afterwards"; }
loaded(){ "$C" print "$D/$S" >/dev/null 2>&1; }
probe(){ [ -f "$1" ] && [ -x "$1" ] || fail "$1 is not a program"; R=$("$1" replica self-check --boot-seconds 60) || fail "the program does not pass its self-check: $R"
 G=$(printf '%s\n' "$R" | python3 -I -c 'import json,re,sys
r=json.loads(sys.stdin.read().strip().split("\n")[-1]); print(next((v for k,v in r.items() if "igest" in k and isinstance(v,str) and re.fullmatch("[0-9a-f]{64}",v)),""))'); }
start(){ "$C" bootstrap "$D" "$P" || fail "the service did not start. Start it with: launchctl bootstrap $D $P"; }
halt(){ OLD=$(daemon || true); if [ "$1" = running ]; then loaded || fail "the service $S is not loaded"; [ -n "$OLD" ] || fail "no running daemon holds the lock"; fi
 echo "stopping the service, daemon ${OLD:-none}"; if loaded; then "$C" bootout "$D/$S" || true; fi; i=0
 while loaded || { [ -n "$OLD" ] && kill -0 "$OLD" 2>/dev/null; }; do i=$((i+1)); [ "$i" -le "$W" ] || fail "daemon $OLD still runs after $W s; no file was changed. Start the service again with: launchctl bootstrap $D $P"; sleep 1; done
 LATE=$(daemon || true); [ -z "$LATE" ] || fail "daemon $LATE took over meanwhile; no file was changed"
 off || { start; fail "the sync is no longer off; nothing was changed"; }; }
keep(){ K=$F/$1-$(date +%Y-%m-%d-%H%M%S); mkdir "$K" "$K/state" "$K/native" "$K/boot"
 for n in $BOOT; do [ ! -f "$E/$n" ] || cp -p "$E/$n" "$K/boot/"; done
 for n in $STATE sync.json; do [ ! -f "$F/$n" ] || cp -c -p "$F/$n" "$K/state/" 2>/dev/null || cp -p "$F/$n" "$K/state/"; done
 for n in $BIN; do [ ! -f "$N/$n" ] || cp -c -p "$N/$n" "$K/native/" 2>/dev/null || cp -p "$N/$n" "$K/native/"; done
 (cd "$K" && find state native boot -type f -exec shasum -a 256 {} + > SHA256SUMS); [ -f "$K/native/repo" ] || { start; fail "no installed program in $N"; }; }
put(){ T=$N/.repo.swap-$$; cat "$1" > "$T"; chmod 755 "$T"; [ "$(sum "$T")" = "$2" ] || { rm -f "$T"; start; fail "the copy is not whole; the old program runs again"; }; mv -f "$T" "$N/repo"; }
watch(){ i=0; while :; do p=$(daemon || true); if [ -n "$p" ] && [ "$p" != "$OLD" ] && [ -f "$F/health.json" ] && grep -Eq "\"pid\": *$p[,}]" "$F/health.json"; then break; fi
 i=$((i+1)); [ "$i" -le "$W" ] || fail "no healthy daemon after $W s. Way back: sh $0 back '$K'"; sleep 1; done
 [ "$(sum "$N/repo")" = "$1" ] || fail "another program was put in place meanwhile. Way back: sh $0 back '$K'"
 off || fail "THE SYNC IS NOT OFF"; [ "$(sum "$F/sync.json")" = "$(sum "$K/state/sync.json")" ] || fail "sync.json changed"
 [ ! -f "$E/entry.json" ] || [ "$(sum "$E/entry.json")" = "$(sum "$K/boot/entry.json")" ] || echo "note: the boot program changed meanwhile, it is now version $(bootof)"
 echo "daemon $p runs $(printf %.12s "$1"), the sync is off. Kept: $K"; echo "way back: sh '$0' back '$K'"; }
off || fail "the sync is not off"
case "${1:-}" in
 check) probe "${2:?which program}"; settled; echo "boot program: $(bootof)"; echo "passes its self-check: $(sum "$2")"; echo "built from the sources: ${G:-not named by the program}"; echo "running now: daemon $(daemon || echo none), $(sum "$N/repo")" ;;
 install) probe "${2:?which program}"; H=$(sum "$2"); [ "$H" != "$(sum "$N/repo")" ] || fail "this program is installed already"
  settled; halt running; keep before-swap; put "$2" "$H"
  if [ -n "$G" ]; then printf %s "$G" > "$N/repo.digest"; else rm -f "$N/repo.digest"; fi
  [ ! -f "$N/build.json" ] || printf '{"version":1,"timeoutSeconds":21600}' > "$N/build.json"
  printf '{"version":1,"ok":true,"sha256":"%s","reason":"","atMs":%s000}' "$H" "$(date +%s)" > "$N/gate.json"
  start; watch "$H" ;;
 back) B=${2:?which folder}; [ -f "$B/native/repo" ] && [ -f "$B/SHA256SUMS" ] || fail "$B holds no kept program"
  (cd "$B" && grep -E '  (state|native)/' SHA256SUMS | shasum -a 256 -c - >/dev/null) || fail "the check sums of $B do not match"
  H=$(sum "$B/native/repo"); halt any; keep before-back; put "$B/native/repo" "$H"
  for n in repo.digest gate.json build.json; do rm -f "$N/$n"; [ ! -f "$B/native/$n" ] || cp -p "$B/native/$n" "$N/$n"; done
  for n in $STATE; do rm -f "$F/$n"; [ ! -f "$B/state/$n" ] || cp -p "$B/state/$n" "$F/$n"; done
  start; watch "$H" ;;
 *) fail "check <new binary> | install <new binary> | back <folder>" ;;
esac
