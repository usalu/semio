# usage: requeue.sh "<norm> <mode>" …: marks queue lines as not started, so they run again next
cd /Users/ueli/Documents/semio; S="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM*)/norm-queue.txt.started"
for l in "$@"; do LC_ALL=C grep -vxF "$l" "$S" > "$S.new"; mv "$S.new" "$S"; done; echo '# started runs' >> "$S"; sort -u "$S" -o "$S"; cat "$S"
