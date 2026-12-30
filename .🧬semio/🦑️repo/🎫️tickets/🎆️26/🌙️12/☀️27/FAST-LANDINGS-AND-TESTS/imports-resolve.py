"""🧭️ Every relative import of the TypeScript files of stages names a file of the stages or of live. Usage: python3 -I imports-resolve.py <stage>…  (in landing order)"""
import json,os,re,sys
H=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';held={};gone=set();bad=0
for s in sys.argv[1:]:
    d=json.load(open(H+s+'/stage.json'));gone|=set(d.get('deletes') or [])
    for p in d['bases']:
        if p not in gone:held[p]=H+s+'/tree/'+p
for p,f in held.items():
    if not p.endswith(('.ts','.mjs')):continue
    for m in re.findall(r'(?:from ?|import\( ?|import ?|new URL\( ?)"(\.\.?/[^"]+)"',open(f,encoding='utf8').read()):
        t=os.path.normpath(os.path.join(os.path.dirname(p),m))
        if t not in held and not (os.path.exists(R+t) and t not in gone):bad+=1;print('MISSING',p.split('🏗️build/',1)[-1],'->',m)
print(len(held),'files,',bad,'imports without a file');sys.exit(1 if bad else 0)
