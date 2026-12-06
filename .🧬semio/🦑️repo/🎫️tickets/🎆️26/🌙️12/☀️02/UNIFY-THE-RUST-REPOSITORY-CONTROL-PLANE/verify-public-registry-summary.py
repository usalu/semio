"""📚 Exercise localized workspace tool inventories against a frozen native binary."""
import hashlib,json,os,subprocess,sys,tempfile
from pathlib import Path
t=Path(__file__).resolve().parent;g=t/'🗑️generated';root=next(p for p in t.parents if (p/'Cargo.toml').exists());actor=Path(sys.argv[1]).resolve()
launcher=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json")
registry=Path("🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json")
original=(root/registry).read_bytes()
policy=json.loads(original)
selected=next(tool for tool in policy['tools'] if tool['id']=='node')
initial=dict(selected['summary'])
env={k:v for k,v in os.environ.items() if not k.startswith('SEMIO_') and k!='REPO_ROOT'}
evidence=[]
with tempfile.TemporaryDirectory(prefix="reg-",dir=g) as work:
    workspace=Path(work)
    for item in (launcher,Path(json.loads((root/launcher).read_bytes())['language']['protocol'])):
        target=workspace/item;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes((root/item).read_bytes())
    (workspace/'package.json').write_text('{"workspaces":[]}');(workspace/'📋️project.json').write_text('{}')
    target=workspace/registry;target.parent.mkdir(parents=True,exist_ok=True)
    for phase in ['original','translated','restored']:
        selected['summary']={'de':'Eigenes Werkzeug','en':'Workspace tool'} if phase=='translated' else initial
        target.write_bytes(json.dumps(policy,ensure_ascii=False).encode() if phase=='translated' else original)
        for language in ['en','de']:
            q=subprocess.run([actor,'--repo',workspace,'--lang='+language,'tools','list','--json'],env=env,cwd=workspace,capture_output=True,text=True,timeout=20)
            if q.returncode:raise RuntimeError((phase,language,q.stderr[-600:]))
            row=next(tool for tool in json.loads(q.stdout) if tool['id']=='node')
            assert row['summary']==selected['summary']
            evidence.append({'phase':phase,'language':language,'summary':row['summary'][language]})
digest=hashlib.file_digest(actor.open('rb'),'sha256').hexdigest()
(g/'routes'/('public-registry-summary-'+digest[:12]+'.json')).write_text(json.dumps({'sha256':digest,'cases':evidence},indent=2));print(digest,len(evidence))
