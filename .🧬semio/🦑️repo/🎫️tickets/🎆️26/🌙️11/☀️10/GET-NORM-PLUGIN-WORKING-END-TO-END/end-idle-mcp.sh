#!/bin/sh
# 🧹️ end-idle-mcp.sh: ends the unused `repo dev mcp stdio os` servers of the norm child sessions; each reserves 991 MB of the build ledger. Touches only servers whose parent is a claude process of one of the 15 norm sessions.
norms="6f174846 5e0119f3 c0254343 bed6df49 66ad4832 311ae91c 2693ef5a 9cbbd9be f51a2965 fcd74170 e8ce9a46 d5d27b8f 293e6cdf b09e2083 ce09b406"
for p in $(pgrep -f 'repo dev mcp stdio os'); do
  case $(ps -o command= -p "$p") in "repo dev mcp stdio os "*) ;; *) continue ;; esac
  parent=$(ps -o ppid= -p "$p" | tr -d ' ')
  session=$(ps eww -p "$parent" | grep -oE 'CLAUDE_CODE_HOST_SESSION_ID=local_[0-9a-f]{8}' | head -1 | sed 's/.*local_//')
  [ -n "$session" ] || continue
  case " $norms " in *" $session "*) kill -TERM "$p" && echo "ended $p of session $session" ;; esac
done
