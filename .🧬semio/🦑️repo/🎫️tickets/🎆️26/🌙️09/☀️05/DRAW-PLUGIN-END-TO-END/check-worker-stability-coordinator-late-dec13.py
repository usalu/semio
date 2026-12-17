"""🧪 Run the real disk or process observation changes with isolated host ports."""

from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
from hashlib import sha256
import json
import re
import subprocess
import sys

ticket=Path(__file__).parent
out=ticket/"🗑️generated"
name=("worker-linux-bounded-sampling-peer-dec13" if "--linux-bounded" in sys.argv else
      "worker-descendant-one-sample-dec13" if "--descendants" in sys.argv else
      "worker-peer-disk-failed-reclaim-backoff-dec13" if "--peer" in sys.argv else
      "worker-hard-disk-reclaim-backoff-dec13")
selected = None
if "--reconciled" in sys.argv:
    assert "--linux-bounded" in sys.argv and "--baseline" not in sys.argv
    with ZipFile(out / (name + ".zip")) as previous:
        selected = set(json.loads(previous.read("stage.json"))["bases"])
    name = "worker-stability-coordinator-late-dec13"
with ZipFile(out/(name+".zip")) as z:
    manifest=json.loads(z.read("stage.json"))
    sources={Path(path).resolve():z.read("tree/"+path).decode() for path in manifest["bases"] if selected is None or path in selected}
for path,data in sources.items():
    expected=manifest["outputs"][str(path.relative_to(Path.cwd()))]
    assert sha256(data.encode()).hexdigest()==expected,path
with TemporaryDirectory(prefix="disk-retry-",dir=out) as folder:
    scratch=Path(folder)
    local={p:scratch/f"module-{i}{p.suffix}" for i,p in enumerate(sources)}
    tests,=(p for p in sources if p.suffix==".ts" and any("🧪" in part for part in p.parts))
    local[tests]=scratch/"worker-capacity.test.ts"
    if "--baseline" in sys.argv:
        if "--linux-bounded" in sys.argv:
            with ZipFile(out/"worker-descendant-one-sample-dec13.zip") as original:
                for p in sources:
                    name="tree/"+str(p.relative_to(Path.cwd()))
                    if p!=tests and name in original.namelist():
                        sources[p]=original.read(name).decode()
        elif "--peer" in sys.argv:
            with ZipFile(out/"worker-hard-disk-reclaim-backoff-dec13-dependencies-peer.zip") as capture:
                sources.update((p,capture.read("peer/"+manifest["bases"][str(p.relative_to(Path.cwd()))]).decode())
                               for p in sources if p!=tests)
        else:
            sources.update((p,p.read_text()) for p in sources if p!=tests)
    for path,body in sources.items():
        def resolved(match):
            original=(path.parent/match[1]).resolve()
            return "from "+json.dumps((local[original] if original in local else original).as_posix(),ensure_ascii=False)
        text=re.sub(r'from ["\'](\.{1,2}/[^"\']+)["\']',resolved,body)
        if path==tests and ("--descendants" in sys.argv or "--linux-bounded" in sys.argv):
            text=text.replace('new URL("./🐍️.py",import.meta.url)',
                              "new URL("+json.dumps((path.parent/"🐍️.py").as_uri())+")")
        local[path].write_text(text)
    subprocess.run(["repo","tools","exec","--light","bun","--","test","./"+local[tests].name],cwd=scratch,check=True)
