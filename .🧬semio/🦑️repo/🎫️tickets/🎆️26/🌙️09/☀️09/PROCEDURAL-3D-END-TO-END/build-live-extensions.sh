#!/bin/sh
# 🧩️ Builds the BRep then Math flow extension components natively, one at a time; usage: build-live-extensions.sh LOGPREFIX
cd "/Users/ueli/Documents/semio" || exit 1
for k in brep math; do
  n=0; while [ $n -lt 5 ]; do n=$((n+1))
    if [ $k = math ]; then A=--math; else A=; fi
    "/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/build-live-brep.mjs" $A > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/🗑️generated/$1-$k-$n.log" 2>&1
    grep -aq '"reason":"build-finished","success":true' "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/🗑️generated/$1-$k-$n.log" && { echo ok > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/🗑️generated/$1-$k.status"; break; }
    sleep 20
  done
  [ -f "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/🗑️generated/$1-$k.status" ] || echo failed > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/🗑️generated/$1-$k.status"
done
