"""Lists every source file that imports a 3D or flow name from the shared UI entry."""
import re,os,sys,subprocess
names=set(sys.argv[1].split())
files=subprocess.run(['git','ls-files','-co','--exclude-standard','-z','--','*.ts','*.tsx'],capture_output=True,text=True).stdout.split('\0')
pat=re.compile(r'(?:import|export)\s+(type\s+)?\{([^}]*)\}\s*from\s*["\'](@semio-tech/ui-react(?:/runtime)?|[^"\']*ui/🎯️targets/⚛️react/[^"\']*)["\']',re.S)
for f in files:
    if not f or f.startswith('.🧬semio') or not os.path.isfile(f): continue
    s=open(f,errors='ignore').read()
    for m in pat.finditer(s):
        hit=[n.strip() for n in m.group(2).split(',') if re.sub(r'^type\s+','',n.strip()).split(' as ')[0].strip() in names]
        if hit: print(f, '|', 'TYPE ' if m.group(1) else '', ', '.join(hit))
