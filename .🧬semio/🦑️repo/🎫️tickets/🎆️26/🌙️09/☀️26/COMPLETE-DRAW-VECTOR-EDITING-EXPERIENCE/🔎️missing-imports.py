"""Read-only: every relative import of the framework's and the plugins' TypeScript whose target does not exist."""
import os,re,subprocess,time,sys,json
ROOT='/Users/ueli/Documents/semio'
def git(*a):
    return subprocess.run(['git','--no-optional-locks','-C',ROOT,'-c','core.quotepath=off',*a],capture_output=True,text=True).stdout
def listed(*a):
    return [f for f in git('ls-files','-z',*a,'--','🧰️framework','✏️s').split('\0') if f.endswith(('.ts','.tsx','.mts','.cts'))]
tracked=set(listed('--cached'))
files=sorted(tracked|set(listed('--others','--exclude-standard')))
SPEC=re.compile(r'''(?:^\s*(?:import|export)\b[^\n;'"]*?\bfrom\s*|^\s*import\s*|\bimport\(\s*|\brequire\(\s*|^\s*\}\s*from\s*)["'](\.{1,2}/[^"'\n]+)["']''',re.M)
COMMENT=re.compile(r'/\*.*?\*/',re.S)
EXT=('','.ts','.tsx','.d.ts','.js','.json','/index.ts','/index.tsx','/index.js')
found={}
for f in files:
    if '/node_modules/' in f or '/.cache/' in f or '🎫️tickets' in f: continue
    try: text=open(os.path.join(ROOT,f),encoding='utf-8',errors='replace').read()
    except OSError: continue
    for m in SPEC.finditer(COMMENT.sub('',text)):
        spec=re.sub(r'\\u\{([0-9a-fA-F]+)\}|\\u([0-9a-fA-F]{4})',lambda u:chr(int(u.group(1) or u.group(2),16)),m.group(1)).split('?')[0].split('#/')[0]
        spec=spec.encode('utf-16','surrogatepass').decode('utf-16','replace')
        if '${' in spec: continue
        target=os.path.normpath(os.path.join(os.path.dirname(f),spec))
        full=os.path.join(ROOT,target)
        if any(os.path.exists(full+e) for e in EXT): continue
        if spec.endswith(('.js','.mjs')) and any(os.path.exists(os.path.splitext(full)[0]+e) for e in ('.ts','.tsx','.d.ts')): continue
        found.setdefault(target,{}).setdefault(f,spec)
ignored=set(git('check-ignore','--no-index','-z',*[t for t in found]).split('\0')) if found else set()
rows=[]
for target,users in sorted(found.items()):
    built=target in ignored or '🤖️generated' in target or '/🕸️bindings/' in target or '/interfaces/' in target or 'preview2-shim' in target
    importer=sorted(users)[0]
    brought=git('log','-1','--format=%h %as','-S',users[importer].split('/')[-1],'--',importer).strip() or ('uncommitted' if importer in tracked else 'untracked file')
    past=git('log','--all','-1','--format=%h %as','--',target).strip()
    date=time.strftime('%m-%d %H:%M',time.localtime(os.path.getmtime(os.path.join(ROOT,importer))))
    rows.append({'target':target,'generated':built,'importers':sorted(users),'date':date,'brought':brought,'target_in_git':past or 'never'})
json.dump(rows,open(sys.argv[1],'w'),ensure_ascii=False,indent=1)
missing=[r for r in rows if not r['generated']]
print(len(files),'files;',len(rows),'missing targets;',len(rows)-len(missing),'are build outputs or ignored;',len(missing),'are sources nobody shared or that were removed')
for r in missing:
    print(f"- {r['target']}\n    <- {r['importers'][0]}{' (+%d more)'%(len(r['importers'])-1) if len(r['importers'])>1 else ''} [{r['date']}; {r['brought']}; target in git: {r['target_in_git']}]")
