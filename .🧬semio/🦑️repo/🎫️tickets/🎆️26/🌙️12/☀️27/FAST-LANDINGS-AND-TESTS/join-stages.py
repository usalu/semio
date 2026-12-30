"""🔗️ Joins stages that build on each other into one check stage on live's text, so that `repo stage test` sees them together. The later stage wins; its base must be the text of the stage below it, or live's.
Usage: python3 -I join-stages.py <CHECK-name> <first stage> <second stage>…   Never land the result."""
import hashlib,json,os,shutil,sys
H=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';name,*parts=sys.argv[1:];N=H+name+'/'
sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None
assert 'CHECK' in name and parts
def live(part):
    d=json.load(open(H+part+'/stage.json'));gone=d.get('deletes') or []
    return all(sha(R+p)==sha(H+part+'/tree/'+p) for p in d['bases'] if p not in gone) and not any(os.path.exists(R+p) for p in gone)
for part in [p for p in parts if live(p)]:print('live already, left out:',part);parts.remove(part)
if not parts:sys.exit('every part is live already')
bases,held,deletes={},{},set()
for part in parts:
    S=H+part+'/';stage=json.load(open(S+'stage.json'));gone=set(stage.get('deletes') or [])
    for path in {**stage['bases'],**dict.fromkeys(gone)}:
        under=sha(held[path]) if path in held else None if path in deletes else sha(R+path);want=stage['bases'].get(path)
        if want!=under:sys.exit(f'{part}: {path} stands on {str(want)[:10]}, below it is {str(under)[:10]}')
        bases.setdefault(path,sha(R+path))
        if path in gone:deletes.add(path);held.pop(path,None)
        else:held[path]=S+'tree/'+path;deletes.discard(path)
if os.path.isdir(N):shutil.rmtree(N)
for path,source in held.items():
    os.makedirs(os.path.dirname(N+'tree/'+path),exist_ok=True);shutil.copy2(source,N+'tree/'+path)
os.makedirs(N+'base')
for path,base in bases.items():
    if base:shutil.copyfile(R+path,N+'base/'+base)
json.dump({'version':1,'id':name,'lane':'agent','title':'Check only, never land: '+' + '.join(parts),'after':[],'bases':bases,'deletes':sorted(p for p in deletes if bases[p])},open(N+'stage.json','w'),ensure_ascii=False,indent=2);print(name,len(bases),'files')
