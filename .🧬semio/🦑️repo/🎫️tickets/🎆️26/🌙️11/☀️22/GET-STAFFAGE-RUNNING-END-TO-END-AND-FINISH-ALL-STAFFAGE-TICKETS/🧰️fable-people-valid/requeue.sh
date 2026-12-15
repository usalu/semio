#!/bin/zsh
# ⏫ Puts people at the head (or with END=1 at the end) of the proof queue of `fix.sh`, under its lock: requeue.sh "<steps>" <id>…
source "${0:A:h}/env.sh"
steps="$1"; shift
until mkdir "$G/proof/.lock" 2> /dev/null; do sleep 0.2; done
if [[ "${END:-}" == 1 ]]; then for a in "$@"; do echo "$a|$steps" >> "$G/queue.txt"; done
else { for a in "$@"; do echo "$a|$steps"; done; cat "$G/queue.txt"; } > "$G/queue.new" && mv "$G/queue.new" "$G/queue.txt"; fi
rmdir "$G/proof/.lock"
