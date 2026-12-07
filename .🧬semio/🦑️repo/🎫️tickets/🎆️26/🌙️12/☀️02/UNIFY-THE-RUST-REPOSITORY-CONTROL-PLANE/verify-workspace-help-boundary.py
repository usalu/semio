"""📖 Exercise standard and independently modified workspace routing through the public binary."""
from pathlib import Path
import hashlib, json, os, shutil, subprocess, sys, tempfile

binary=Path(sys.argv[1]).resolve(strict=True)
ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
origin=Path.cwd()
cli=next(origin.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli"))
launcher=next(cli.parent.glob("🚀*/🗂*/🔣*.json")).relative_to(origin)
registry=next(cli.parent.glob("📚*/🎛*/🗂*/🔣*.json")).relative_to(origin)
router=Path("📜️script.ts")
rows=[]
with tempfile.TemporaryDirectory(prefix="help-",dir=generated) as folder:
    root=Path(folder)
    for source in (Path("package.json"),Path("📋️project.json"),launcher,registry,router):
        path=root/source
        path.parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(origin/source,path)
    for variation in ["standard","router","registry"]:
        for source in (router,registry):
            data=(origin/source).read_bytes()
            if variation=="router" and source==router:data=data.replace(b"Monorepo",b"Customer",1)
            if variation=="registry" and source==registry:data=data.replace(b"examples",b"examplez",1)
            (root/source).write_bytes(data)
        for words in [["examples","--help"],["./📜️script.ts","examples","--help"]]:
            env=dict(os.environ,SEMIO_WORKSPACE_ROOT=str(root),SEMIO_LANGUAGE="en",SEMIO_REPO_PROFILE="1")
            output=subprocess.run([binary,*words],cwd=root,env=env,capture_output=True,timeout=30)
            events=[line.split("\t") for line in output.stderr.decode(errors="replace").splitlines()]
            native=any(len(e)>=7 and e[2]=="cli.native.served" and e[-1]=="workspace-help" for e in events)
            fallback=any(len(e)>=7 and e[2]=="door.runtime" for e in events)
            row=dict(variation=variation,words=words,native=native,fallback=fallback,status=output.returncode)
            rows.append(row)
            assert native==(variation=="standard") and fallback!=native,row
            if native:assert output.returncode==0 and output.stdout.startswith(b"examples - "),row
report=dict(binary=hashlib.sha256(binary.read_bytes()).hexdigest(),rows=rows)
(generated/"routes/workspace-public-help-boundaries.json").write_text(json.dumps(report,indent=2))
print(json.dumps(report))
