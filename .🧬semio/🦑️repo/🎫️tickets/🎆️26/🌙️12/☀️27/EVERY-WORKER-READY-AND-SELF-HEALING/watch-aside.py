"""🧹️ Waits until the mesh's clean-up of this Mac has said something new about one set-aside folder, prints every step of that round with sizes and reasons, and the free disk before and after. Reads only. Usage: watch-aside.py <folder name> <hours>"""
import json,os,shutil,sys,time
n,end=sys.argv[1],time.time()+3600*float(sys.argv[2]);P=os.path.expanduser('~/Library/Application Support/semio/fleet/mesh/collect.jsonl');F='/Users/ueli/Documents/semio/.cache/b/'+n
g=lambda b:round((b or 0)/2**30,2);free=lambda:g(shutil.disk_usage('/System/Volumes/Data').free);t0=time.time()*1000;pos=os.path.getsize(P);print(time.strftime('%T'),'watching, free',free(),flush=True);hit=0
while time.time()<end:
    s=os.path.getsize(P)
    if s<pos:pos=0
    with open(P,errors='replace') as f:
        f.seek(pos);t=f.read();cut=t.rfind('\n')+1;pos+=len(t[:cut].encode('utf8','replace'))
    for l in t[:cut].split('\n'):
        try:d=json.loads(l)
        except ValueError:continue
        if d.get('name') in('scratch',):continue
        print(time.strftime('%T',time.localtime(d['atMs']/1000)),d.get('name'),d.get('state'),d.get('path'),g(d.get('bytes')),'freed',g(d.get('freedBytes')),(d.get('en')or'')[:200],flush=True)
        if n in l:hit=time.time()
    if hit and time.time()-hit>300 or not os.path.isdir(F):break
    time.sleep(10)
print(time.strftime('%T'),'folder still there:',os.path.isdir(F),'| free',free())
