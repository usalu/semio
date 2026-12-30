#!/bin/bash
# 🪫️ One native render server for the time the capacity queue is starved: a single process in low-memory mode that starts and goes on only while the kernel reports normal memory pressure. A job that stopped the server twice is refused.
here="$(cd "$(dirname "$0")" && pwd)"; queue="$1"; name="$2"; cd /Users/ueli/Documents/semio || exit 1
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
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
  until [ "$(sysctl -n kern.memorystatus_vm_pressure_level)" -eq 1 ]; do sleep 3; done
  "$BUN" --smol "$here/server.ts" "$queue" "$name" calm; code=$?
  requeue
  [ $code -ge 128 ] && echo "[$name] stopped with $code, waiting" && sleep 20
done
