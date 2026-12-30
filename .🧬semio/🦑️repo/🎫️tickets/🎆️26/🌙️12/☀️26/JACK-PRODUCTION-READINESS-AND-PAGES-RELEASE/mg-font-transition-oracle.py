import json, sqlite3
from pathlib import Path
c=sqlite3.connect(':memory:')
for r in json.loads((Path(__file__).parent/'mg-font-transition-cases.json').read_text()):
 v=c.execute("select case when ?='wasip2' then 0 when ?=? and ? then 1 else 0 end",(r['target'],r['before'],r['after'],r['sameMarkup'])).fetchone()[0]
 assert bool(v)==r['reuse'],r
print('five transition cases passed')
