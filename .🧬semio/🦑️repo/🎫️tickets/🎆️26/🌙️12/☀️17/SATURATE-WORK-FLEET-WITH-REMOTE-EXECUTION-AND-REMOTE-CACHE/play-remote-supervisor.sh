#!/bin/bash
# 🛡️ Self-check of the persistent play build: every 30 s it checks that play-remote-cargo-forever.sh lives and starts it again (detached) when it died while passes still lack their .wasm files; ends when all passes returned or after 72 h.
cd "$(git rev-parse --show-toplevel)" || exit 2
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; O="$T/🗑️generated/remote-cargo"
end=$(( $(date +%s) + 259200 ))
while [ $(date +%s) -lt $end ]; do
  if ! pgrep -f "play-remote-cargo-forever.sh" >/dev/null; then
    if grep -q "^all passes returned" "$O/forever.log" 2>/dev/null && [ "$(tail -1 "$O/forever.log" | cut -c1-17)" = "all passes return" ]; then echo "all done $(date -u +%FT%TZ)" >> "$O/supervisor.log"; exit 0; fi
    echo "restart forever $(date -u +%FT%TZ)" >> "$O/supervisor.log"
    python3 - "$T/play-remote-cargo-forever.sh" <<'P'
import os,sys
if os.fork()==0:
    os.setsid()
    if os.fork()==0:
        fd=os.open(os.devnull,os.O_RDWR);[os.dup2(fd,i) for i in (0,1,2)]
        os.execv("/bin/bash",["bash",sys.argv[1]])
    os._exit(0)
P
  fi
  sleep 30
done
