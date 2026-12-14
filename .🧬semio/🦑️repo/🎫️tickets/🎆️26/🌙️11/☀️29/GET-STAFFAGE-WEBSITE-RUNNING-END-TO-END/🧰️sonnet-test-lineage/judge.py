"""⚖️ Describe local vs head blobs of every non-identical staffage file (read-only)."""
import json,os,time,collections,sys
T=os.path.dirname(os.path.abspath(__file__))+'/../'
R='/Users/ueli/Documents/semio/'
P='🎓️teaching/🏛️architecture/🧍️staffage/'
o=json.load(open(T+'🗑️generated/sonnet-test-lineage/classify.json'))
ev=collections.defaultdict(list)
for l in open(T+'🗑️generated/sonnet-test-lineage/events.jsonl','rb'):
    try:e=json.loads(l)
    except Exception: continue
    ev[e['path']].append(e)
def blob(s): return open('/Volumes/semio-store/v1/blobs/%s/%s'%(s[:2],s),'rb').read()
def mk(b):
    t=b.decode('utf8','replace')
    return ('cap' if t.lstrip().startswith('@capability') else '')+('+adapter' if 'defineTestAdapter' in t else '')
def when(p,s):
    r=[e for e in ev[p] if e.get('sha256')==s]
    if not r: return '-'
    e=max(r,key=lambda e:int(e['hlc'].split('-')[0]));return time.strftime('%d %H:%M',time.localtime(int(e['hlc'].split('-')[0])/1000))+' '+e['hlc'].split('-',2)[2]
for x in o:
    if x['cls'] in('identical','local-only'):continue
    p=x['path'];l=open(R+p,'rb').read();h=blob(x['head']) if x['head'] else b''
    print(x['cls'][:5],p[len(P):],'|L',len(l),mk(l),when(p,x['local']),'|H',len(h),mk(h),when(p,x['head']))
