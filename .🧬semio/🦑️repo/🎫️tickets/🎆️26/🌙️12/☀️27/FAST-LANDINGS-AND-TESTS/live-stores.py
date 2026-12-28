"""🔎️ Size, time and checksum of the live store files the banned tests could reach, for a comparison before and after. Usage: python3 -I live-stores.py save|compare <file>"""
import hashlib,json,os,sys
B='/Users/ueli/Documents/semio/.cache/b/';out={}
for f in ('p/fixed.dir','d/image.json','d/fixed.dir','l/image.json','r'):
    p=B+f
    if os.path.isdir(p) or not os.path.exists(p): continue
    s=os.stat(p);out[f]=[s.st_size,s.st_mtime_ns,hashlib.sha256(open(p,'rb').read()).hexdigest()]
for a,ds,fs in os.walk(B+'r'):
    if a.count('/')-B.count('/')>=4: ds[:]=[]
    ds[:]=[d for d in ds if d not in ('u','build-telemetry','registry')]
    for x in fs+ds: out[os.path.relpath(a+'/'+x,B)]='entry'
if sys.argv[1]=='save': json.dump(out,open(sys.argv[2],'w'),ensure_ascii=False);print('saved',len(out));sys.exit()
old=json.load(open(sys.argv[2]));bad=[k for k in {**old,**out} if old.get(k)!=out.get(k)];print('unchanged' if not bad else 'CHANGED '+str(bad[:8]));sys.exit(1 if bad else 0)
