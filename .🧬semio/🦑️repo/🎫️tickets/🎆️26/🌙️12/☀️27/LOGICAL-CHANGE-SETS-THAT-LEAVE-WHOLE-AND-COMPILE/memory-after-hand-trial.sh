#!/bin/zsh
# ⏭️ Begins the memory trial as soon as the hand-tool trial has ended, latest wait until 11:40; the barrier stands from that minute to the end of the trial.
T="${0:A:h}"; H="$HOME/.local/share/semio"; L="$H/light-turns/another-heavy-turn"
running() { ps -ww -axo command | LC_ALL=C grep -E "hand-trial-(main|release)" | LC_ALL=C grep -vc "grep" }
while (( $(running) > 0 )); do [[ $(date +%H%M) -ge 1140 ]] && { print "NOT BEGUN: the hand-tool trial still runs at 11:40"; exit 5; }; sleep 3; done
print "hand-tool trial has ended $(date +%T)"
[[ -e "$L" ]] && { print "NOT BEGUN, another barrier: $(cat "$L")"; exit 4; }
print "change-sets: memory trial begins, laid $(date +%T)" > "$L"; trap '[[ -e "$L" ]] && unlink "$L"' EXIT; trap 'exit 130' INT TERM HUP
python3 -I "$T/../FAST-LANDINGS-AND-TESTS/hub-calm.py" store 2>&1 | tail -1 | cut -c1-110
python3 -I "$T/memory-trial-beats.py" &
repo capacity run --memory=6144 -- zsh "$T/memory-trial-start.sh" "$H/second-build-program-15/repo" /Users/Shared/semio-store/v1/native/darwin-aarch64/001797831175781-fb1d489bee6b1ff4/repo 2>&1 | grep --line-buffered -vE "^Run|^\[cap|refused"
python3 -I "$T/../FAST-LANDINGS-AND-TESTS/hub-calm.py" store 2>&1 | tail -1 | cut -c1-110
print "over $(date +%T)"
