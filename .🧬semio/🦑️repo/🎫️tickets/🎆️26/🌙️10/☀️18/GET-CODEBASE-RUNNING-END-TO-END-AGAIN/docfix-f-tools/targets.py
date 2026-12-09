import json,re,subprocess,sys
files=subprocess.run(['rg','--files','-g','📋️project.json','-g','!node_modules','-g','!.🧬semio','-g','!.cache','.'],capture_output=True,text=True).stdout.split('\n')
t={}
for f in files:
    if not f: continue
    try: m=json.load(open(f,encoding='utf8'))
    except Exception: continue
    if 'name' in m: t.setdefault(m['name'],set()).update(m.get('targets',{}).keys())
miss=0
for f in sys.argv[1:]:
    for m in re.finditer(r'repo (?:--tool=\w+ )?run ((?:@[\w-]+/)?[\w-]+):([\w-]+)',open(f,encoding='utf8').read()):
        p,tg=m.groups()
        if tg not in t.get(p,()): print('MISSING',f,p,tg); miss+=1
print('missing',miss,'projects',len(t))
