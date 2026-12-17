import runpy,json
from pathlib import Path
p=Path(__file__)
law=runpy.run_path(str(p.with_name('decimal-resumable-law.py')))
rows=[]
for text in law['cases']:
 for value in (text,'-'+text):
  parts=law['input_parts'](value)
  if parts is None or not -324<=parts[1]<=308: continue
  d,s,sticky,negative=parts;want=law['expected'](value)
  rows.append([d.decode(),s,sticky,negative,None if want is None else hex(want)])
out=p.parent/'🗑️generated'/'decimal-fallback'/'round-corpus.json'
out.write_text(json.dumps(rows))
print('round corpus',len(rows))
