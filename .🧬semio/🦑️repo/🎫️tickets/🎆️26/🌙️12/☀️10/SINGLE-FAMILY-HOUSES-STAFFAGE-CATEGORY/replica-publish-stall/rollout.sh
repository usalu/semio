#!/bin/sh
# 🚀 Rollout of the new native replica daemon on g1-m03, run after `repo run repo-mcp:install` succeeded. Steps: 1 verify, 2 self-check, 3 place + gate, 4 restart, 5 proof, 6 stopgap removal.
set -e
ENTRY="$HOME/Library/Application Support/semio/fleet/entry"
PLIST="$HOME/Library/LaunchAgents/tech.semio.fleet.replica.plist"
cd /Users/ueli/Documents/semio
echo "1 installed repo:"; ls -l "$HOME/.local/bin/repo"
NEW=$(ls -t .cache/b/r/m/u/l/*/t-*/release/repo 2>/dev/null | head -1)
[ -n "$NEW" ] || NEW="$HOME/.local/bin/repo"
echo "candidate: $NEW"
echo "2 self-check:"; "$NEW" replica self-check | tee /tmp/self-check.out; grep -q '"ok":true' /tmp/self-check.out
echo "3 place:"; cp "$ENTRY/native/repo" "$ENTRY/native/repo.before-lineage" ; cp "$NEW" "$ENTRY/native/repo.part"; mv "$ENTRY/native/repo.part" "$ENTRY/native/repo"; shasum -a 256 "$ENTRY/native/repo" | cut -d' ' -f1 > "$ENTRY/native/repo.digest"; rm -f "$ENTRY/native/gate.json"
echo "4 restart:"; launchctl kickstart -k "gui/$(id -u)/tech.semio.fleet.replica"
echo "waiting for the gate and the native daemon (boot.mjs self-checks and hands over)"; i=0; while [ $i -lt 60 ]; do [ -f "$ENTRY/native/gate.json" ] && break; sleep 10; i=$((i+1)); done; cat "$ENTRY/native/gate.json"
echo "5 proof:"
python3 -c "import json;s=json.load(open('$ENTRY/state.json'));print({k:s[k] for k in ('phase','source','digest','reason') if k in s})"
ls -lT /Volumes/semio-store/v1/heads | grep g1-m03
python3 -c "import json;a=json.load(open('/Volumes/semio-store/v1/origins/g1-m03/attest.json'));print('code',a['code'][:12],{k:v for k,v in a.items() if 'ublish' in k})"
grep -a -c '"event":"lineage"\|stale_refused\|lineage' "$HOME/Library/Logs/semio-fleet-replica.log" || true
python3 - <<'PY'
import json
try:
    e=json.load(open('/Volumes/semio-store/v1/origins/g1-server/replica-errors.json')); print('g1-server holds g1-m03:', 'g1-m03' in json.dumps(e))
except Exception as x: print('replica-errors.json:',x)
PY
echo "6 stopgap (only after the native daemon runs and keeps up): remove SEMIO_FLEET_BOOT_KILL_MS from the plist and reload"
echo "  /usr/libexec/PlistBuddy -c 'Delete :EnvironmentVariables:SEMIO_FLEET_BOOT_KILL_MS' '$PLIST' && launchctl bootout gui/\$(id -u) '$PLIST'; launchctl bootstrap gui/\$(id -u) '$PLIST'"
