#!/bin/bash
# 🔁️ Keeps one render server alive inside one capacity grant: the grant of the `repo capacity run` around this loop covers the server, so it does not ask a second time. A job that stopped the server twice is refused.
here="$(cd "$(dirname "$0")" && pwd)"; queue="$1"; name="$2"; cd /Users/ueli/Documents/semio || exit 1
requeue() {
  for f in "$queue"/*."$name".run; do
    [ -e "$f" ] || continue
    b="${f%.$name.run}"
    if [ -e "$b.again" ]; then echo "this job stopped the render server twice (memory): ask for fewer stages, a smaller --width or a coarser scale" > "$b.log"; mv "$f" "$b.done"; echo 3 > "$b.exit"
    else touch "$b.again"; mv "$f" "$b.job"; fi
  done
}
requeue
while [ ! -e "$queue/stop" ]; do
  repo tools exec --light bun -- --smol "$here/server.ts" "$queue" "$name"
  requeue
  sleep 1
done
