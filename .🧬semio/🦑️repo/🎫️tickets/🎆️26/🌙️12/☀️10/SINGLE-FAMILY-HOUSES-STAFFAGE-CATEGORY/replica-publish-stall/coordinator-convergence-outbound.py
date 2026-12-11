import sqlite3,os,sys,json,hashlib,collections
ST='/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/'
R='/Users/ueli/Documents/semio/'
db=sqlite3.connect(ST+'idx.sqlite',timeout=300)
rows=[];cnt=collections.Counter()
for p in open(sys.argv[1],encoding='utf-8').read().splitlines():
    p=p[2:] if p.startswith('./') else p
    if not p or p.endswith('.restore-tmp') or '/🗑️generated/' in p:continue
    try:L=hashlib.sha256(open(R+p,'rb').read()).hexdigest()
    except Exception:continue
    ev=db.execute("select ms,seq,org,op,sha from ev where path=? order by ms,seq,hlc",(p,)).fetchall()
    puts=[e for e in ev if e[3]=='put']
    if not ev:cls='never-published'
    elif puts and puts[-1][4]==L:cls='published-newest'
    elif ev[-1][3]!='put' and not puts:cls='only-nonput'
    elif any(e[4]==L for e in puts):cls='older-version-in-journal'
    else:cls='unpublished-bytes'
    cnt[cls]+=1
    if cls not in('published-newest',):rows.append((cls,p,L,puts[-1][2] if puts else '',puts[-1][4] if puts else '',os.path.getmtime(R+p)))
json.dump({'counts':cnt,'rows':rows},open(sys.argv[2],'w'),ensure_ascii=False);print(cnt)
