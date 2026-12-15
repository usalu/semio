#!/bin/sh
# DRAFT, not applied: the one manual command of a machine with a boot program older than the boot channel (boot 16 to 25: m02 m07 m10 m16 m18; boot below 16: m04 m11 m19). Run once as the replica account (macOS or Linux), from any folder:  sh enrol-once.sh
# After it, the boot program 44 or newer updates itself from the store pin (boot channel), runs `enrol` at every boot and adopts native binaries: this is the last manual step.
set -eu
case "$(uname -s)" in
 Darwin) ENTRY="$HOME/Library/Application Support/semio/fleet/entry"; RESTART='launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica' ;;
 Linux) ENTRY="${XDG_DATA_HOME:-$HOME/.local/share}/semio/fleet/entry"; RESTART='systemctl --user restart semio-fleet-replica' ;;
 *) echo "windows: see operator-actions-1212.md step C"; exit 2 ;;
esac
RT="$(command -v node || command -v bun)"
STORE="$("$RT" -e 'console.log(JSON.parse(require("fs").readFileSync(process.argv[1],"utf8")).store)' "$ENTRY/entry.json")"
PIN="$("$RT" -e 'const f=require("fs"),s=process.argv[1];for(const d of Object.values(JSON.parse(f.readFileSync(s+"/v1/bootstrap/event-pins.json","utf8")).pins))if(f.existsSync(s+"/v1/bootstrap/code/"+d+"/sealed.json")){console.log(d);break}' "$STORE")"
SRC="$(ls -d "$STORE"/v1/bootstrap/code/"$PIN"/files/*/*/*/*/*/*/*entry)"
"$RT" "$SRC"/*.mjs install --worktree "$(cat "$ENTRY/worktree")" --store "$STORE"
eval "$RESTART"
case "$(uname -s)" in Linux) command -v sshd >/dev/null 2>&1 || [ -x /usr/sbin/sshd ] || echo "sshd missing: sudo apt-get install -y openssh-server (the binary only; the service stays off)";; esac
