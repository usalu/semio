import difflib,hashlib,json,pathlib,re
base=pathlib.Path('.').resolve();ticket=pathlib.Path(__file__).parent;out=ticket/'🗑️generated'/'array-work-cut';out.mkdir(parents=True,exist_ok=True)
paths=[
'✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock',
'🌎️hub/Cargo.lock',
'✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock',
'✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock',
'✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock',
'✏️s/🔌️plugins/🎪️demonstrator/🏭️bridge/Cargo.lock',
'✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.lock',
'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock',
]
name='semio-s-artifact-stdio-xlsx-base-array-work'
newblock='''[[package]]
name = "semio-s-artifact-stdio-xlsx-base-array-work"
version = "0.1.0"
dependencies = [
 "semio-framework-value",
 "semio-os-kernel",
 "semio-plugin",
 "semio-s-artifact-stdio-contract",
 "semio-s-artifact-stdio-xlsx-base-commands",
 "semio-s-artifact-stdio-xlsx-base-model",
 "semio-s-artifact-stdio-xlsx-base-mutations",
 "semio-s-artifact-stdio-xlsx-base-reference-work",
 "semio-ui-locale",
]

'''
pre={};delta=[]
for filename in paths:
 p=pathlib.Path(filename);old=p.read_text();pre[filename]=hashlib.sha256(old.encode()).hexdigest()
 if f'name = "{name}"' in old:raise RuntimeError('array leaf already in '+filename)
 m=re.search(r'(?m)^\[\[package\]\]\nname = "semio-s-artifact-stdio-xlsx-base"\n.*?(?=^\[\[package\]\]|\Z)',old,re.S)
 if not m:raise RuntimeError('base package absent '+filename)
 block=m.group();needle=' "semio-s-artifact-stdio-xlsx-base-commands",\n'
 if block.count(needle)!=1:raise RuntimeError('commands dependency not unique '+filename)
 edited=block.replace(needle,f' "{name}",\n'+needle,1)
 new=old[:m.start()]+edited+newblock+old[m.end():]
 delta.append(''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),fromfile='a/'+filename,tofile='b/'+filename,n=3)))
(out/'locks.patch').write_text(''.join(delta));(out/'locks-preimages.sha256.json').write_text(json.dumps(pre,ensure_ascii=False,indent=2));print(json.dumps({'lockfiles':len(paths),'note':'staged delta, not regenerated or applied'}))
