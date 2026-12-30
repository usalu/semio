"""⏱️ What new tools cost the workers after a landing: every 30 s, per active worker, from the fleet store: which tools it serves (`serving.json`), how busy it is (`host.json`) and what it has booked (`grants.json`); from the scheduler how many remote jobs it runs. Reads only.
Usage: python3 -I tools-renewal.py sample <HH:MM end> <out.jsonl>   |   python3 -I tools-renewal.py report <out.jsonl> [<HH:MM from> <HH:MM to>]
A build is one stretch in which a worker says it serves its previous tools while newer ones are made; its start is the worker's own "behind for N s"."""
import os as _os;_os.environ['SEMIO_REPO_SELF_REINSTALL']='off'  # a direct call of repo may start its own reinstall on the hub (29 December)
import collections,json,os,re,subprocess,sys,time
O='/Users/Shared/semio-store/v1/origins/'
def rd(f):
    try:
        with open(f,encoding='utf8') as h:return json.load(h)
    except (OSError,ValueError):return None
def one(m,jobs):
    s,h,g=(rd(O+m+'/'+f) for f in('serving.json','host.json','grants.json'));now=time.time()
    if not h or now-h['atMs']/1000>600:return None
    v=(s or {}).get('verdict') or {};b=re.search(r'behind for (\d+) s',v.get('en',''));t=(s or {}).get('updatedMs',0)/1000
    fresh=g and now-g['atMs']/1000<300
    return {'why':v.get('reason'),'serves':v.get('serves'),'state':(v.get('detail') or '')[:12],'since':round(t-int(b[1])) if b else None,'at':round(t),'failed':'failed' in v.get('en',''),'busy':h['cpu']['busyPercent'],'load':h['cpu']['load'][0],'free':h['memory']['availableMegabytes'],'jobs':jobs.get(m),'booked':[[x.get('operation'),x.get('label'),x.get('ageSeconds')] for x in (g or {}).get('top',[])] if fresh else None}
def safe(m,jobs):
    try:return one(m,jobs)
    except Exception as e:print(time.strftime('%H:%M:%S'),m,'not read:',type(e).__name__,str(e)[:80],flush=True)
def sample(end,out):
    stop=time.mktime(time.strptime(time.strftime('%Y-%m-%d ')+end,'%Y-%m-%d %H:%M'))
    while time.time()<stop:
        begin=time.time();jobs={}
        try:jobs={w['origin']:w['running'] for w in json.loads(subprocess.run(['repo','remote-execution','status','--language=en'],cwd='/Users/ueli/Documents/semio',capture_output=True,encoding='utf8',errors='replace',timeout=25).stdout)['server']['workers']}
        except Exception as e:print(time.strftime('%H:%M:%S'),'scheduler not read:',type(e).__name__,flush=True)
        row={m:x for m in sorted(d for d in os.listdir(O) if d.startswith('g1-m')) for x in [safe(m,jobs)] if x}
        with open(out,'a',encoding='utf8') as h:h.write(json.dumps({'at':round(begin),'workers':row},ensure_ascii=False)+'\n')
        time.sleep(max(1,30-(time.time()-begin)))
def report(out,begin='00:00',end='24:00'):
    R=[r for r in (json.loads(l) for l in open(out,encoding='utf8')) if begin<=time.strftime('%H:%M',time.localtime(r['at']))<end]
    if not R:sys.exit('no samples in this range')
    T=lambda x:time.strftime('%H:%M:%S',time.localtime(x));print('samples',len(R),T(R[0]['at']),'to',T(R[-1]['at']));mid=lambda v:sorted(v)[len(v)//2] if v else None;alld=[]
    for m in sorted({m for r in R for m in r['workers']}):
        builds=[];open_=None;b1,b0,j1,j0=[],[],[],[];books=collections.Counter()
        for r in R:
            w=r['workers'].get(m)
            if not w:continue
            behind=w['why']=='previous' and w['since'] is not None
            if behind and (open_ is None or abs(w['since']-open_['since'])>90):
                if open_:builds.append(open_)
                open_={'since':w['since'],'end':None,'failed':False}
            if behind:open_['failed']|=w['failed'];open_['last']=r['at'];[books.update([x[1] or x[0]]) for x in w['booked'] or []]
            elif open_:open_['end']=w['at'] if w['why']=='sealed' else r['at'];builds.append(open_);open_=None
            (b1 if behind else b0).append(w['busy']);(j1 if behind else j0).append(w['jobs'] or 0)
        done=[round((x['end']-x['since'])/60,1) for x in builds if x['end']];alld+=done
        print(m,'| builds',len(builds)+(open_ is not None),'| finished, min',done,'| open for',round((R[-1]['at']-open_['since'])/60) if open_ else '-','min'+(' FAILED' if open_ and open_['failed'] else ''),'| cpu % building',mid(b1),'else',mid(b0),'| remote jobs building',round(sum(j1)/len(j1),1) if j1 else None,'else',round(sum(j0)/len(j0),1) if j0 else None,'| share of time building',round(100*len(b1)/max(1,len(b1)+len(b0))),'% |',dict(books.most_common(4)))
    print('finished builds',len(alld),'median',mid(alld),'min',min(alld,default=None),'max',max(alld,default=None))
if __name__=='__main__':sample(*sys.argv[2:4]) if sys.argv[1]=='sample' else report(*sys.argv[2:5])
