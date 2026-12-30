"""🖊️ Gives the body of the DJ setup its own thin ink hull after `run.py` has written it: 0.1 mm on paper at 1:50, 1:100 and 1:200, where the 0.25, 0.18 and 0.12 mm of the style drown platters, tonearms and knobs.

Usage: python3 used-turntable-dj-setup-outline.py <rendition.json>
"""
import json,sys
HULLS={50:0.1,100:0.1,200:0.1}
file=sys.argv[1]
text=open(file,encoding="utf-8").read()
drawings,volumes=text.split('    "volumes": {',1)
for scale,width in HULLS.items():
    head=f'"denominator": {scale},'
    assert volumes.count(head)==1 and "outlineMm" not in volumes.split(head)[1][:60]
    volumes=volumes.replace(head,f'{head}\n        "outlineMm": {width},')
text=drawings+'    "volumes": {'+volumes
json.loads(text)
open(file,"w",encoding="utf-8").write(text)
