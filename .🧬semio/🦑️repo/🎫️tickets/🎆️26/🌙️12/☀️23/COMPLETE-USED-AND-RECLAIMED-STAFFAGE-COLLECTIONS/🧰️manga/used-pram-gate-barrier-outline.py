"""🖊️ Gives the published body of the barrier its own thin ink hull after `run.py` has written it: 0.1 mm on paper at 1:50 and 1:100, where the 0.25 and 0.18 mm of the style close the white 60 mm tube.

Usage: python3 used-pram-gate-barrier-outline.py <rendition.json>
"""
import json,sys
HULLS={50:0.1,100:0.1}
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
