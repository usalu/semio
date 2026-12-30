"""🕸️ Compares every `📋️runtime` session method list of the bundled host with the classes the built engines declare: `python3 -I host-consistency-wasm.py <diagnostics.json> <capture> <engines>`."""
import json,sys,os,re,glob
d=json.load(open(sys.argv[1])); S,E=sys.argv[2],sys.argv[3]
classes={}
for f in glob.glob(E+'/flow/*.d.ts')+glob.glob(E+'/wasm-packages/*/*.d.ts'):
    if f.endswith('.wasm.d.ts'): continue
    cur=None
    for line in open(f):
        m=re.match(r'export class (\w+)',line)
        if m: cur=classes.setdefault((os.path.basename(f)[:-5],m[1]),set()); continue
        if line.startswith('}'): cur=None
        m=re.match(r'\s+(?:static )?([A-Za-z_]\w*)\(',line)
        if m and cur is not None: cur.add(m[1])
for mod in d['modules']:
    path=os.path.join(S,os.path.dirname(mod),'🔣️.json')
    if '📋️runtime' not in mod or not os.path.exists(path): continue
    j=json.load(open(path))
    for key,value in j.items():
        if isinstance(value,list) and value and all(isinstance(v,str) for v in value):
            want=set(value); best=max(classes,key=lambda k:len(classes[k]&want))
            if len(classes[best]&want)>2: print(mod.split('🧱️elements/')[-1],key,len(want),best,'missing:',sorted(want-classes[best]))
