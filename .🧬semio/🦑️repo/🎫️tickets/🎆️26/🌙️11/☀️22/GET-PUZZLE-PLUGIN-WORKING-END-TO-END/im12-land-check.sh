#!/usr/bin/env bash
# 🔎 Checks the landed step (b) and census: clone-source lib, jobs lib without testkit, jobs tests. Fast lane, --locked.
here=$(cd "$(dirname "$0")" && pwd); cd /home/deck/semio || exit 1
g=$here/🗑️generated
"$here/fastcheck.sh" "$g/land-1.log" -p semio-framework-value-clone-source --lib; echo "clone-source lib exit $?" >> "$g/land-summary.log"
"$here/fastcheck.sh" "$g/land-2.log" --manifest-path /home/deck/semio/✏️s/🔌️plugins/🧩️puzzle/Cargo.toml -p semio-s-plugin-puzzle-jobs --lib; echo "jobs lib exit $?" >> "$g/land-summary.log"
"$here/fastcheck.sh" "$g/land-3.log" --manifest-path /home/deck/semio/✏️s/🔌️plugins/🧩️puzzle/Cargo.toml -p semio-s-plugin-puzzle-jobs --tests --features testing; echo "jobs tests exit $?" >> "$g/land-summary.log"
echo finished >> "$g/land-summary.log"
