"""📖 Match both workspace routes into the build help catalogue against authored snapshots."""
from pathlib import Path
import json,os,subprocess,sys
binary=Path(sys.argv[1]).resolve(strict=True)
root=Path.cwd()
catalogue=next(root.glob("🧰*/🛍*/🦑*/🔨*/📚*/🏗*/⚙*/🧪*/🧫*/📖*/🔣*.json"))
pages=json.loads(catalogue.read_bytes())["snapshots"]
for language in ("en","de"):
    for prefix in ([],["./📜️script.ts"]):
        for operation in ([],["tools","exec"]):
            argv=[*prefix,"repo",*operation,"--help","--lang="+language]
            output=subprocess.run([binary,*argv],capture_output=True,timeout=25,env=dict(os.environ,SEMIO_LANGUAGE=language,SEMIO_REPO_PROFILE="1"))
            expected="\n".join(pages[language][" ".join(operation) or "root"])+"\n"
            events=[l.split("\t") for l in output.stderr.decode(errors="replace").splitlines()]
            assert output.returncode==0 and output.stdout.decode()==expected,(argv,output.returncode)
            assert any(len(e)>=7 and e[2]=="cli.native.served" and e[-1]=="workspace-help" for e in events),argv
            print(language,argv,len(output.stdout),flush=True)
