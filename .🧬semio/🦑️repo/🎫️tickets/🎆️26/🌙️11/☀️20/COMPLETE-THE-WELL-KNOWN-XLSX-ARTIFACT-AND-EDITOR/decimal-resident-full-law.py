import runpy,json
from pathlib import Path
p=Path(__file__)
law=runpy.run_path(str(p.with_name('decimal-resumable-law.py')))
rows=[]
for text in law['cases']:
 for value in (text,'-'+text):
  bits=law['expected'](value)
  rows.append([value,None if bits is None else hex(bits)])
out=p.parent/'🗑️generated'/'decimal-fallback'/'boxed'/'full-corpus.json'
out.write_text(json.dumps(rows))
print('resident full corpus',len(rows))
