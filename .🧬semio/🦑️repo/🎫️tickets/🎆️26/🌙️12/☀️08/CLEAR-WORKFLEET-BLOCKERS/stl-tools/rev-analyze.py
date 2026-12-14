import json,subprocess,re,urllib.parse,os,collections
ROOT="/Users/ueli/Documents/semio"
c=json.load(open('rev-cands.json'))
def blob(h): return b"" if h is None else subprocess.run(["git","cat-file","blob",h],cwd=ROOT,capture_output=True).stdout
rows=[]
for x in c:
    a=blob(x['A']);b=blob(x['B'])
    p=urllib.parse.unquote(x['path'])
    ext=os.path.splitext(p)[1]
    tok=lambda s:set(re.findall(rb'[A-Za-z_][A-Za-z0-9_]{5,}',s))
    ta,tb=tok(a),tok(b)
    only_b=sorted(tb-ta); only_a=sorted(ta-tb)
    rows.append(dict(x,p=p,ext=ext,la=len(a),lb=len(b),nb=len(only_b),na=len(only_a),only_b=[s.decode() for s in only_b[:40]]))
json.dump(rows,open('rev-analysis.json','w'),ensure_ascii=False,indent=1)
print(collections.Counter(r['ext'] for r in rows))
for r in rows:
    print(r['commit'][:5],r['ext'],r['la'],r['lb'],r['nb'],r['na'],r['p'][-70:])
