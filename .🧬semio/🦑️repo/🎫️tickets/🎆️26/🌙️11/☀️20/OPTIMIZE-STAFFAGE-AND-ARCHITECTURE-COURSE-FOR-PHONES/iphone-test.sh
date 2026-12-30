#!/bin/sh
# 📱️ Serves the course site to phones in the same Wi-Fi until Ctrl+C; nothing is published. Without a course server the site keeps answers on the phone.
cd "$(dirname "$0")/../../../../../../.." || exit 1
here='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11'
ip=$(ipconfig getifaddr en0 || ipconfig getifaddr en1) || { echo "No Wi-Fi address found"; exit 1; }
out=.cache/course-phone-test
PROCTOR_URL="http://$ip:6070" SITE_DIRECT_RUNTIME=node SITE_DIRECT_VITE_ARGS="--outDir $PWD/$out" node "$here/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/site-direct.ts" build prototype > .cache/course-phone-test.log 2>&1 || { tail -5 .cache/course-phone-test.log; exit 1; }
echo; echo "Open this on the iPhone:  http://$ip:6070"; echo "Stop with Ctrl+C."; echo
exec node "$here/☀️20/OPTIMIZE-STAFFAGE-AND-ARCHITECTURE-COURSE-FOR-PHONES/course-static-stack.mjs" "$out" 6070 8799 "$ip"
