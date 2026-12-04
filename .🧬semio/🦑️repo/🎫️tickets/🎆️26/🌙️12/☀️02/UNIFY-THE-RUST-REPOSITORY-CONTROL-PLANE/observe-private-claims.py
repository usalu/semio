"""🔍️ Observe a new claim in the private, unpublished compiler partition."""
from pathlib import Path
import time,os,json
t=Path(__file__).resolve().parent
r=Path('/Volumes/semio-exec-proof/q/.cache/b/r')
start=time.monotonic(); seen=set()
while time.monotonic()-start<180:
    if (r/'image.json').exists():
        print('image published',flush=True);break
    for p in (r/'m/u/k').glob('**/*'):
        path=str(p.relative_to(r))
        if path in seen:continue
        row=dict(path=path,seconds=round(time.monotonic()-start,3))
        try:
            if p.is_file():row['record']=p.read_bytes()[:1200].decode('utf-8','replace')
        except FileNotFoundError:continue
        print(json.dumps(row),flush=True);seen.add(path)
    time.sleep(.025)
