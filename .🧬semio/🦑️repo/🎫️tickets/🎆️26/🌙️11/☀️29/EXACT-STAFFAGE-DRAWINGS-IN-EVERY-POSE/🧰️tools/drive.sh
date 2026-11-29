#!/bin/zsh
# 🚚️ The two long parts of the proof of written assets as requests to the memory queue, one after the other: per asset the matrix (`prove.sh <id> matrix`, 1500 MB) and `🧊️model-catalog` (`prove.sh <id> modelcat`, 2700 MB). With `--after <name>` it first waits (at most six hours) until the run `<name>` of `q.sh` has ended. drive.sh [--after <name>] <id>…
source "${0:A:h}/env.sh"
if [[ "$1" == --after ]]; then timeout 21600 zsh -c "until grep -qs ' $2 exit ' '$GEN/log/runs.txt'; do sleep 20; done"; shift 2; fi
for a in "$@"; do
  grep -qs "^sha-256" "$GEN/proof/$a.txt" || { echo "$a is not written" >> "$GEN/log/runs.txt"; continue; }
  zsh "$X/q.sh" 1500 10800 "matrix-$a" prove.sh "$a" matrix
  zsh "$X/q.sh" 2700 7200 "modelcat-$a" prove.sh "$a" modelcat
done
