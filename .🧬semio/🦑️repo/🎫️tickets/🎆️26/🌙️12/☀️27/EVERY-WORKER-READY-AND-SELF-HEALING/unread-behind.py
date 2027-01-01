"""📖️ How far each worker is behind the hub by its own reading position: the age of the first entry of the hub's journal it has not read, and how many are unread, split into git objects and everything else. An entry read but not yet applied is not in it (see its queue). Reads only. The columns are read by relief.py of change-sets: do not change them without telling that session. Usage: unread-behind.py"""
import json,os,time,sys
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../FAST-LANDINGS-AND-TESTS'));import macs
S='/Users/Shared/semio-store/v1/origins/';D=S+'g1-server/segments/';seg=sorted(x for x in os.listdir(D) if x.endswith('.jsonl') and not x.startswith('._'));size={x:os.path.getsize(D+x) for x in seg};now=time.time()
print('| machine | first unread entry of the hub | minutes behind | unread: git objects | other | read, not applied |')
for m in macs.asked():
    a=json.load(open(S+'g1-'+m+'/attest.json'));c=a['cursors'].get('g1-server')
    if not c:print('|',m,'| no position |');continue
    first=None;git=other=0
    for x in seg:
        n=int(x[:-6])
        if n<c['segment']:continue
        with open(D+x,'rb') as f:
            f.seek(c['bytes'] if n==c['segment'] else 0)
            for l in f.read(size[x]).split(b'\n'):
                try:e=json.loads(l)
                except ValueError:continue
                if not e.get('path'):continue
                t=int(e['hlc'].split('-')[0])/1000
                if t>a['wallMs']/1000:continue
                first=first or t
                if e['path'].startswith('.git/objects'):git+=1
                else:other+=1
    print('|',m,'|',time.strftime('%d. %H:%M',time.localtime(first)) if first else 'none','|',round((a['wallMs']/1000-first)/60,1) if first else 0,'|',git,'|',other,'|',a['queue']['incoming'],'|')
