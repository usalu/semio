#!/bin/sh
# ⏸️ Ends the running site journey once the named group has reported. Usage: sh <this file> <journey output> <group>
until grep -q "^== $2 " "$1"; do sleep 3; done
pkill -TERM -f 'site-journey.sh .*candidate' ; pkill -TERM -f 'journey.mjs --url http://127.0.0.1:60355/'
sleep 2; pkill -TERM -f 'pages-server.mjs .*candidate'
echo "journey paused after $2 $(date +%T)"
