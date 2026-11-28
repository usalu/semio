#!/usr/bin/env bash
cd /home/deck/semio
until [ "$(free -m | awk '/Mem:/{print $7}')" -ge 7000 ] && repo capacity status 2>&1 | grep -q ' 0 waiting'; do sleep 30; done
exec repo capacity run --memory=6000 -- timeout 21600 bash "/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/lguest-build.sh" > "/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/lclose2-build-4.log" 2>&1
