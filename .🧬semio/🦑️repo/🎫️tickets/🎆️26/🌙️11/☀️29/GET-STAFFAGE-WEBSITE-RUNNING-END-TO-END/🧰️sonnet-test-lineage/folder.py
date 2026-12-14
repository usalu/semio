"""📜️ Print the journal history of every file of one staffage test folder against the local bytes."""
import json,os,sys,time,hashlib,collections
T=os.path.dirname(os.path.abspath(__file__))+'/../'
R='/Users/ueli/Documents/semio/';S='🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/'
ev=collections.defaultdict(list)
for l in open(T+'🗑️generated/sonnet-test-lineage/events.jsonl','rb'):
    try:e=json.loads(l)
    except Exception: continue
    ev[e['path']].append(e)
for d in sys.argv[1:]:
    print('###',d)
    for p in sorted(k for k in ev if k.startswith(S+d+'/')):
        try: loc=hashlib.sha256(open(R+p,'rb').read()).hexdigest()
        except Exception: loc=None
        seq=[];last=None
        for e in sorted(ev[p],key=lambda e:tuple(int(x) for x in e['hlc'].split('-',2)[:2])):
            k=(e['operation'],e.get('sha256'))
            if k==last: continue
            last=k;seq.append('%s%s:%s%s'%(time.strftime('%d.%H',time.localtime(int(e['hlc'].split('-')[0])/1000)),e['hlc'].split('-',2)[2][3:],'DEL' if e['operation']=='delete' else e['sha256'][:6],'*' if e.get('sha256')==loc else ''))
        print(' ',p[len(S+d)+1:],'local',(loc or 'none')[:6],' '.join(seq[-7:]))
