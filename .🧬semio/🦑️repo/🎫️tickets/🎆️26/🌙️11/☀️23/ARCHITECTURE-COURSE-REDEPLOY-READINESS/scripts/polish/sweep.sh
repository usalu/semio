#!/bin/bash
# usage: sweep.sh <tag> [viewports] ; one invocation per viewport+scheme with retries
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS"
tag=$1; vps=${2:-375x812,430x932,768x1024,1024x1366,1440x900,1920x1080,2560x1440}
rm -f "$T/🗑️generated/polish/$tag.jsonl"
for vp in ${vps//,/ }; do for s in light dark; do
  for try in 1 2 3; do
    IDIOM_REPORT=1 node "$T/ui/idiom-audit.mjs" $vp $s > "$T/🗑️generated/polish/one.tmp" 2>/dev/null && grep -q '^{' "$T/🗑️generated/polish/one.tmp" && break
  done
  cat "$T/🗑️generated/polish/one.tmp" >> "$T/🗑️generated/polish/$tag.jsonl"
done; done
python3 - "$T/🗑️generated/polish/$tag.jsonl" <<'P'
import json,sys
n=0
for l in open(sys.argv[1]):
    try:d=json.loads(l)
    except: continue
    if d.get('intro'):
        if d.get('overlap'): print('INTRO',d['viewport'],d['scheme'],d['step'],d['overlap']);n+=1
    elif d.get('summary'):
        print(d['viewport'],d['scheme'],d['screen'],d['summary'],'|',(d['target']+d['scroll']+d['overlay']+d['contrast']+d['radius']+d['shadow']+d['gap']+d['boundingBoxMismatch'])[:2]);n+=1
print('TOTAL screens with hits',n)
P
