#!/bin/zsh
# 🛡️ The whole commands with a memory warden that holds: first with the text that had the fault (60d88e79), which must let the command through, then the nine states with the mended text. Usage, from the checkout root: outside/warden-proof.sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; H=~/.local/share/semio; M=$H/bounded-mirrors/turn-9
python3 -I "$T/outside/program-text.py" stage
python3 -I - "$H/a-waiting-command-waits-outside-stage" "$M" <<'P'
import json,os,shutil,sys
for p in json.load(open(sys.argv[1]+"/stage.json"))["bases"]:
    if "🧪️tests" not in p:shutil.copyfile(sys.argv[1]+"/tree/"+p,sys.argv[2]+"/"+p)
P
cp "$T/outside/policy-filled.json" "$M/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚶️outside/🔣️.json"
echo "#### counter-check: the text with the fault"; WAIT_SECONDS=45 python3 -I "$T/outside/real-command.py" --warden | grep -aE '^(went|WHILE|exit)'
python3 -I "$T/outside/program-text.py" stage
echo "#### nine states with the mended text"; python3 -I "$T/outside/half-commands.py" --warden
echo "#### END of the warden"; date
