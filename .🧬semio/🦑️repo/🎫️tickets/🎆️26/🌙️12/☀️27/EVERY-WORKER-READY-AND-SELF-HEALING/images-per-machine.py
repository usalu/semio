"""💿️ How many disk images each worker has mounted, from its newest saved `mesh status` answer in 🗑️generated/mesh: all, build lanes, other images of ours, images of others. Images attached without a volume are not in it. Reads only. Usage: images-per-machine.py"""
import glob,json,time,sys,os
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../FAST-LANDINGS-AND-TESTS'));import macs
S='/Users/Shared/semio-store/v1/origins/g1-';print('| machine | images | lanes | ours besides | others | at | Rust store |')
for m in macs.asked():
    best=None
    for f in glob.glob(f'🗑️generated/mesh/{m}*.txt'):
        t=open(f).read()
        try:r=json.JSONDecoder().raw_decode(t[t.find('{'):])[0]['result']
        except(ValueError,KeyError):continue
        if r.get('mounts') is not None and (best is None or r['wallMs']>best['wallMs']):best=r
    r=[x for x in json.load(open(S+m+'/partitions.json'))['partitions'] if x['name']=='r'];kind=((r[0].get('store')or{}).get('backing') or '?') if r else 'none now'
    if best is None:print('|',m,'| no answer |||||',kind,'|');continue
    d=[x['path'] for x in best['mounts'] if x['device'].startswith('/dev/disk') and x['path']!='/' and not x['path'].startswith('/System')];l=[x for x in d if '/m/u/l/' in x];o=[x for x in d if x not in l and('.cache/b/' in x or '/.l/' in x)]
    print('|',m,'|',len(d),'|',len(l),'|',len(o),'|',len(d)-len(l)-len(o),'|',time.strftime('%H:%M',time.localtime(best['wallMs']/1000)),'|',{'none':'plain folder'}.get(kind,kind),'|')
