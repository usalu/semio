cd /Users/ueli/Documents/semio
while :; do
  find .cache/b/r/m/u/l -maxdepth 7 -type d -name fingerprint -exec sh -c 'for d; do touch "$d/semio-used"; done' _ {} + 2>/dev/null
  sleep 2400
done
