#!/usr/bin/env python3
"""Typechecks the whole repo by partition: every .ts/.tsx directory subtree is covered exactly once, subtrees above LIMIT files are split by child, small siblings are grouped. Records peak tsc RSS and result per partition to a TSV.
usage: typecheck-partitions.py plan|run <out-dir> [limit]"""
import os,subprocess,sys,time,json,threading
ROOT=os.getcwd()
EX={'node_modules','.cache','.git','.lv','temp','dist','out','coverage','reports','log','Users','w','media','🗑️generated','📤️dist'}
def skip(n):return n in EX or n.startswith('.')
def count(d):
    n=0
    for r,ds,fs in os.walk(d):
        ds[:]=[x for x in ds if not skip(x)]
        n+=sum(1 for f in fs if f.endswith(('.ts','.tsx')))
    return n
def direct(d):return [os.path.join(d,f) for f in sorted(os.listdir(d)) if os.path.isfile(os.path.join(d,f)) and f.endswith(('.ts','.tsx')) and not f.startswith('.')]
def split(d,limit):
    c=count(d)
    if c==0:return []
    if c<=limit:return [(c,[d])]
    parts=[];loose=direct(d)
    group=[];gc=len(loose)
    if loose:group=list(loose)
    for k in sorted(x for x in os.listdir(d) if os.path.isdir(os.path.join(d,x)) and not skip(x)):
        p=os.path.join(d,k);kc=count(p)
        if kc==0:continue
        if kc>limit:
            parts+=split(p,limit)
        elif gc+kc>limit:
            parts.append((gc,group));group=[p];gc=kc
        else:
            group.append(p);gc+=kc
    if group:parts.append((gc,group))
    return parts
def plan(limit):
    out=[];rootfiles=direct('.')
    top=[x for x in sorted(os.listdir('.')) if os.path.isdir(x) and not skip(x)]
    grouped=list(rootfiles);gc=len(rootfiles)
    for t in top:
        c=count(t)
        if c==0:continue
        if c>limit:out+=split(t,limit)
        elif gc+c>limit:out.append((gc,grouped));grouped=[t];gc=c
        else:grouped.append(t);gc+=c
    if grouped:out.append((gc,grouped))
    return out
def sample(stop,peak):
    while not stop.is_set():
        r=subprocess.run(['ps','-axo','rss=,command='],capture_output=True,text=True).stdout
        for l in r.splitlines():
            if 'typescript/lib/tsc.js' in l:
                try:peak[0]=max(peak[0],int(l.split(None,1)[0])//1024)
                except ValueError:pass
        time.sleep(2)
if __name__=='__main__':
    mode,out=sys.argv[1],sys.argv[2];limit=int(sys.argv[3]) if len(sys.argv)>3 else 1500
    parts=plan(limit);os.makedirs(out,exist_ok=True)
    if os.environ.get('PARTITIONS_JSON'):
        import json;parts=[(int(c),p) for c,p in json.load(open(os.environ['PARTITIONS_JSON']))]
    if mode=='plan':
        for i,(c,p) in enumerate(parts):print(i,c,' '.join(p))
        print('total',sum(c for c,_ in parts));sys.exit(0)
    only=set(int(x) for x in sys.argv[4].split(',')) if len(sys.argv)>4 else None
    order=[int(x) for x in sys.argv[4].split(',')] if len(sys.argv)>4 else range(len(parts))
    for i in order:
        c,p=parts[i]
        log=os.path.join(out,'part-%02d.log'%i);peak=[0];stop=threading.Event();th=threading.Thread(target=sample,args=(stop,peak));th.start()
        began=time.time()
        retries=0
        while True:
          with open(log,'w') as f:code=subprocess.run((['repo','capacity','run','--memory='+os.environ['PART_MEMORY'],'--language=en','--'] if os.environ.get('PART_MEMORY') else [])+['repo','typecheck','--local','--no-importers','--language=en','--']+p,stdout=f,stderr=subprocess.STDOUT).returncode
          if code==2 and os.environ.get('PART_MEMORY') and 'could give out only' in open(log,errors='replace').read():
            retries+=1;print(i,'grant refused, retry',retries,flush=True);time.sleep(120);continue
          break
        stop.set();th.join()
        errs=sum(1 for l in open(log,errors='replace') if ' error TS' in l)
        with open(os.path.join(out,'partitions.tsv'),'a') as t:t.write('%d\t%d\t%d\t%d\t%d\t%d\t%d\t%s\n'%(i,c,code,errs,peak[0],int(time.time()-began),retries,' '.join(p)))
        print(i,c,'exit',code,'errors',errs,'peakMB',peak[0],'retries',retries,flush=True)
