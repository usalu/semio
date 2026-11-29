#!/bin/zsh
# 🚚️ The two long parts of the proof of one written asset as two requests to the memory queue, one after the other: the matrix (`prove.sh <id> matrix`) and `🧊️model-catalog` (`prove.sh <id> modelcat`). With `--after <name>` it first waits (at most six hours) until the run `<name>` of `q.sh` has ended. drive.sh <id> <matrix megabytes> <model-catalog megabytes> [--after <name>]
source "${0:A:h}/env.sh"
a="$1"
[[ "$4" == --after ]] && timeout 21600 zsh -c "until grep -qs ' $5 exit ' '$GEN/log/runs.txt'; do sleep 20; done"
zsh "$F/q.sh" "$2" 10800 "matrix-$a" prove.sh "$a" matrix
zsh "$F/q.sh" "$3" 7200 "modelcat-$a" prove.sh "$a" modelcat
