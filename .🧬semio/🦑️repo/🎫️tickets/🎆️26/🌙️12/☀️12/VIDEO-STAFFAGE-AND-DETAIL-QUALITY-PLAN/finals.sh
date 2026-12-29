#!/bin/zsh
S="/Users/niloufarghandehariyoon/Developer/semio/videos/logs"; mkdir -p "$S"
cd /Users/niloufarghandehariyoon/Developer/semio
export PATH="$HOME/.local/share/semio/launcher/bin:$PATH"
export SEMIO_TEACHING_SPEECH_ROOT="$PWD/.🧬semio/🎓️teaching/⚡️cache/videos/speech"
code=0
for v in "$@"; do
  free=$(df -k /System/Volumes/Data | tail -1 | awk '{print int($4/1024)}')
  if [ "$free" -lt 1500 ]; then echo "STOP before $v: only ${free} MB free"; exit 3; fi
  start=$(date +%s)
  native() { bun "🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python/🧱️native/🟦️.ts" > /dev/null 2>&1; }
  native
  for attempt in 1 2 3; do
    bun "🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📜️script.ts" render --language de --audience speaker --video "$v" --profile final --jobs 2 --output-root ./videos --no-play > "$S/final_$v.log" 2>&1
    c=$?; grep -a -q "Library not loaded.*libcairo" "$S/final_$v.log" || break
    echo "$v: macOS cleared the native libraries, restoring them"; native
  done
  [ $c -ne 0 ] && code=1
  echo "$v exit $c after $(( ($(date +%s)-start)/60 )) min, free $(df -k /System/Volumes/Data | tail -1 | awk '{print int($4/1024)}') MB"
  [ $c -ne 0 ] && grep -a -E "Error|error:|Exception" "$S/final_$v.log" | tail -5 | cut -c1-300
done
ls -la videos/final/de/speaker/rendered
exit $code
