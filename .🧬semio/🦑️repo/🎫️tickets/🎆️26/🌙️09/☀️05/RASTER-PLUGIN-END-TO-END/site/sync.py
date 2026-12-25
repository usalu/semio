"""🔁️ Brings later corrections of l2 into the build folder: copies new and changed source files (lock files only when l2 changed them), deletes files l2 has removed since the last run, and clears the lock step when a manifest changed and the session step only when a project or package manifest changed."""
import hashlib,json,os,shutil,sys
APP,L2='/private/tmp/p6/app','/private/tmp/l2'
STATE,DONE=sys.argv[1],sys.argv[2]
JUNK={'.exit','fill.jsonl','parse_one.rs','.claude/scheduled_tasks.lock'}
LOCAL={'📜️script.ts'}
def digest(path):
    if os.path.islink(path): return 'link:'+os.readlink(path)
    with open(path,'rb') as handle: return hashlib.sha256(handle.read()).hexdigest()
now={}
for folder,folders,files in os.walk(L2):
    folders[:]=[name for name in folders if name not in ('.cache','node_modules','.git')]
    for name in files:
        path=os.path.join(folder,name); relative=os.path.relpath(path,L2)
        if name not in ('--help','--help.pub') and relative not in JUNK|LOCAL: now[relative]=digest(path)
last=json.load(open(STATE)) if os.path.exists(STATE) else {}
copied,removed=[],[]
for relative,value in now.items():
    target=os.path.join(APP,relative)
    if os.path.lexists(target) and digest(target)==value: continue
    if relative.endswith('.lock') and last.get(relative)==value: continue
    os.makedirs(os.path.dirname(target),exist_ok=True)
    if os.path.lexists(target): os.remove(target)
    source=os.path.join(L2,relative)
    if os.path.islink(source): os.symlink(os.readlink(source),target)
    else: shutil.copyfile(source,target); shutil.copymode(source,target)
    copied.append(relative)
for relative in set(last)-set(now):
    target=os.path.join(APP,relative)
    if os.path.lexists(target): os.remove(target); removed.append(relative)
json.dump(now,open(STATE,'w'),ensure_ascii=False)
print(f'copied {len(copied)}, removed {len(removed)}')
for relative in copied+removed: print(' ',relative)
if any(path.endswith(('Cargo.toml','Cargo.lock')) for path in copied+removed) and os.path.exists(os.path.join(DONE,'locks.done')): os.remove(os.path.join(DONE,'locks.done'))
if (copied or removed):
    manifests=any(path.endswith(('Cargo.toml','project.json','package.json')) for path in copied+removed)
    for name in (('session',) if manifests else ())+('bundle','parts','check'):
        if os.path.exists(os.path.join(DONE,name+'.done')): os.remove(os.path.join(DONE,name+'.done'))
