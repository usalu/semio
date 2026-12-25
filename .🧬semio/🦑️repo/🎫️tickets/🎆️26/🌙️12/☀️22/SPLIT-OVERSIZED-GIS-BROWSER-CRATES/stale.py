"""⏳️ Lists staged files whose live version changed since the checkout, with the live change."""
import hashlib,json,pathlib,re,subprocess,sys
root,stage=map(pathlib.Path,sys.argv[1:3])
def rows(o):
    if isinstance(o,dict):
        for k,v in o.items():
            if isinstance(v,str) and re.fullmatch('[0-9a-f]{64}',v) and '/' in k or k in('Cargo.toml','📋️build-owners.json') and isinstance(v,str):yield k,v
            elif isinstance(v,dict) and '/' in k or k in('Cargo.toml','📋️build-owners.json'):yield k,next(x for x in v.values() if isinstance(x,str) and re.fullmatch('[0-9a-f]{64}',x))
            else:yield from rows(v)
    elif isinstance(o,list):
        for v in o:
            if isinstance(v,dict) and 'path' in v:yield v['path'],next((x for x in v.values() if isinstance(x,str) and re.fullmatch('[0-9a-f]{64}',x)),'')
            else:yield from rows(v)
found=dict(rows(json.loads((stage/'stage.json').read_text())));print(len(found),'bases')
for path,base in found.items():
    if not base:continue
    live=root/path
    if hashlib.sha256(live.read_bytes()).hexdigest()!=base:print('##',path);print(subprocess.run(['diff',stage/'base'/base,live],capture_output=True,text=True).stdout[:int(sys.argv[3])])
