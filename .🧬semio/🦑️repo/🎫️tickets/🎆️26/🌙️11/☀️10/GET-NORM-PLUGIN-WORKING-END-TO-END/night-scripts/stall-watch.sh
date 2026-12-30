cd /Users/ueli/Documents/semio
idle=0
while :; do
  n=$(ps axo rss,command | awk '$1>90000 && $2 ~ /toolchains.*\/rustc$/' | wc -l | tr -d ' ')
  q=$(ls .cache/b/r/m/u/q 2>/dev/null | wc -l | tr -d ' ')
  if [ "$n" -eq 0 ] && [ "$q" -gt 0 ]; then idle=$((idle+1)); else idle=0; fi
  [ "$idle" -ge 20 ] && { echo "$(date +%T) no compiler for 10 min, $q units queued, slot: $(grep -oE 'crate-name [a-z0-9_]+' .cache/b/r/m/u/s/0.lock)"; exit 1; }
  sleep 30
done
