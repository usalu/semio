import json,subprocess,hashlib,sys,os
R='/Users/ueli/Documents/semio'
d=json.load(open(sys.argv[1]))
def hs(p):
    r=subprocess.run(['git','cat-file','blob','HEAD:'+p],cwd=R,capture_output=True)
    return hashlib.sha256(r.stdout).hexdigest() if r.returncode==0 else None
def lsha(h,p):
    try: return hashlib.sha256(open(f'{R}/.cache/f/lost/{h}/{p}','rb').read()).hexdigest()
    except: return None
rows=[]
for x in d:
    ev=[e for e in x['events'] if e[3]=='put' or True]
    puts=[e for e in x['events'] if e[3]=='put' and e[1]]
    newest=puts[-1] if puts else None
    puts0=[e for e in x['events'] if e[3]=='put' and e[1]]
    need=x['lost'] or (puts0 and puts0[-1][1]!=x['live'])
    head=hs(x['path']) if need else None
    x['headsha']=head
    x['lostsha']=[(h,lsha(h,x['path'])) for h in x['lost']]
    cat=None
    if newest and x['live']!=newest[1]:
        cat='DIFF'
    elif newest and x['live']==head and not any(e[1]==head for e in puts):
        cat='NEVERHEAD'
    elif x['lostsha'] and any(s!=x['live'] and s!=head for h,s in x['lostsha']):
        cat='LOSTDIR'
    x['cat']=cat; x['newest']=newest
    if cat: rows.append(x)
json.dump(rows,open(sys.argv[2],'w'),ensure_ascii=False,indent=0)
import collections
print(collections.Counter(r['cat'] for r in rows))
for r in rows:
    n=r['newest']
    print(r['cat'],r['path'][-110:],'live=',(r['live'] or 'NONE')[:8],'head=',(r['headsha'] or 'NONE')[:8],'new=',(n[1][:8],n[2],n[0]) if n else None, 'nlost',len(r['lost']))
