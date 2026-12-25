#!/bin/sh
# 📨️ Sends JavaScript (argument or stdin) to the running repl.ts.
[ $# -gt 0 ] && exec curl -s --max-time 240 --data-binary "$1" http://127.0.0.1:6191/
exec curl -s --max-time 240 --data-binary @- http://127.0.0.1:6191/
