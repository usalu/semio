#!/bin/zsh
# 📮️ Queue one job for worker.sh without waiting: q.sh <name> <shell command line…>; the output appears as jobs/<name>.out and jobs/<name>.done when it ended. Inside the job the paths of env.sh are set and the working directory is the repo root.
L="${0:A:h}"; J="$L/../🗑️generated/fable-balance-moment-2/jobs"
name="$1"; shift
rm -f "$J/$name.done" "$J/$name.out" "$J/$name.ran"
{ echo "source '$L/env.sh'"; echo "cd \"\$R\""; echo "$@"; } > "$J/$name.tmp"; mv "$J/$name.tmp" "$J/$name.sh"
