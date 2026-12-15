#!/bin/zsh
# 📮️ Queue one job for worker.sh and wait for it: job.sh <name> <shell command line…>; prints the output. Inside the job `B` is bun, `L` this folder, `S` the staffage product, `C` the catalog, `G` the generated folder; the working directory is the repo root.
L="${0:A:h}"
G="$L/../🗑️generated/fable-balance-moment-2"; J="$G/jobs"
name="$1"; shift
rm -f "$J/$name.done" "$J/$name.out" "$J/$name.ran"
{ echo "source '$L/env.sh'"; echo "cd \"\$R\""; echo "$@"; } > "$J/$name.tmp"; mv "$J/$name.tmp" "$J/$name.sh"
until [[ -e "$J/$name.done" ]]; do sleep 0.5; [[ -e "$J/granted" || -e "$J/$name.sh" ]] || break; done
cat "$J/$name.out"
