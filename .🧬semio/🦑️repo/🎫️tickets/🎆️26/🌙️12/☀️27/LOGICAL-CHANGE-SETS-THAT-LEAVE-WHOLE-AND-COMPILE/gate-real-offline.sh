#!/bin/sh
# usage: gate-real-offline.sh <worker> ; everything of gate-real-run.ts that sends nothing, one after another, each with its exit code and wall time in 🗑️generated/gate-real-offline.log
C="$(cd "$(dirname "$0")" && pwd)"; G="$C/🗑️generated"; mkdir -p "$G"; cd "${C%/.🧬semio/*}" || exit 9; export SEMIO_FLEET_RUN_FALLBACK=off SEMIO_REPO_SELF_REINSTALL=off
one() { s=$(date +%s); /usr/bin/time -l repo --language=en tools exec bun -- "$C/gate-real-run.ts" "--worker=$W" "$@" 2>&1 | grep -v "^ *[0-9]* *[a-z].*\(faults\|reclaims\|swaps\|operations\|messages\|signals\|switches\|retired\|elapsed\|size\)"; echo "== $* wall $(($(date +%s) - s)) s"; uptime; }
W="$1"
{ one --case=good --prepare; one --case=names; one --case=good --dry; one --case=broken --dry; one --case=broken --dry --way=gate; one --case=good --dry --way=gate; } > "$G/gate-real-offline.log" 2>&1
