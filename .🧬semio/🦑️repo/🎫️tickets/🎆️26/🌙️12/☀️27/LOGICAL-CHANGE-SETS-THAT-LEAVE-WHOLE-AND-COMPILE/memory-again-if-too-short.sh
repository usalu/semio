#!/bin/zsh
# 🔁️ If the running memory trial ends by its 30-minute limit for joining, it begins again at once with two hours for it; in every other case nothing happens.
T="${0:A:h}"; OUT="$1"; H="$HOME/.local/share/semio"; L="$H/light-turns/another-heavy-turn"
until grep -q "^over " "$OUT"; do sleep 3; done
grep -q "TimeoutExpired" "$OUT" || { print "no second run needed"; exit 0; }
[[ -e "$L" ]] && { print "NOT BEGUN, barrier of another: $(cat "$L")"; exit 4; }
print "change-sets: memory trial begins again, laid $(date +%T)" > "$L"; trap '[[ -e "$L" ]] && unlink "$L"' EXIT; trap 'exit 130' INT TERM HUP
mv "$H/trial-memory-15" "$H/trial-memory-15-cut-off"
python3 -I "$T/memory-trial-beats.py" &
repo capacity run --memory=6144 -- zsh "$T/memory-trial-start.sh" "$H/second-build-program-15/repo" /Users/Shared/semio-store/v1/native/darwin-aarch64/001797831175781-fb1d489bee6b1ff4/repo 2>&1 | grep --line-buffered -vE "^Run|^\[cap|refused"
print "over $(date +%T)"
