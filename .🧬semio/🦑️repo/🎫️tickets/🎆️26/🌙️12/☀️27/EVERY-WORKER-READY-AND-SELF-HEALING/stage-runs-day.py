"""⏱️ What the readiness stages of the whole fleet did in the last <hours>: seconds by stage and ending, the causes of the failed ones, and for each success whether another machine had finished the same stage digest before. Reads `ready-timings.json` (the last 40 runs of a machine) only. Usage: stage-runs-day.py [24]"""
import collections,glob,json,re,sys,time
h=float(sys.argv[1]) if len(sys.argv)>1 else 24;S=(time.time()-h*3600)*1000;f=lambda t:time.strftime('%d. %H:%M',time.localtime(t/1000));R=[];A=[]
for g in glob.glob('/Users/Shared/semio-store/v1/origins/g1-*/ready-timings.json'):
    for x in json.load(open(g))['runs']: x['m']=g.split('/')[-2][3:];A.append(x);R+= [x] if x['startedMs']>=S else []
T=collections.defaultdict(lambda:[0,0]);C=collections.defaultdict(lambda:[0,0,set()])
def kind(x):
    c=x.get('cause') or {};s=(c.get('summary') or '')+' '+str(c.get('firstError') or '')
    for k,w in(('lock file out of date','is out of date'),('workspace patterns drift','patterns drift'),('waited for the output image','native-fixed-image'),('ended by the memory warden','host warden'),('deadline','deadline'),('stall','Stopped by the supervisor'),('sources changed while reading','snapshot'),('issued path lineage','lineage')):
        if w in s: return k
    return re.sub(r'\s+',' ',s)[:90] or 'no cause kept'
for x in R:
    t=T[(x['stage'],'ok' if x['exit']==0 else 'failed')];t[0]+=1;t[1]+=x['seconds']
    if x['exit']!=0: c=C[(x['stage'],kind(x))];c[0]+=1;c[1]+=x['seconds'];c[2].add(x['m'])
print(len(R),'runs on',len({x['m'] for x in R}),'machines in',h,'h');[print(' ',k,v[0],'runs',v[1],'s',round(v[1]/3600,1),'h') for k,v in sorted(T.items(),key=lambda z:-z[1][1])]
print('failed, by cause:');[print(' ',v[1],'s',v[0],'runs',k[0],'|',k[1],'|',' '.join(sorted(v[2]))) for k,v in sorted(C.items(),key=lambda z:-z[1][1])]
print('successes by digest:')
G=collections.defaultdict(list)
for x in A:
    if x['exit']==0: G[(x['stage'],x['digest'])].append(x)
for k,v in sorted(G.items(),key=lambda z:min(x['startedMs'] for x in z[1])):
    v.sort(key=lambda x:x['endedMs']);n=[x for x in v if x['startedMs']>=S]
    if n: print(' ',k[0],k[1],'first',v[0]['m'],f(v[0]['endedMs']),'| then',[(x['m'],f(x['startedMs']),x['seconds'],{a[0]+a[8:9]:b for a,b in (x.get('units') or {}).items() if b}) for x in v[1:]][:14])
