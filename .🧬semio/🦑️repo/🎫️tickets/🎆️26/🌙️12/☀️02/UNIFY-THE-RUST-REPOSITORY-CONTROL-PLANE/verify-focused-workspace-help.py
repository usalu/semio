"""📖 Compare actual workspace help dispatch with both localized registry renderings."""
from pathlib import Path
import concurrent.futures, hashlib, json, os, subprocess, sys

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
binary=Path(sys.argv[1]).resolve(strict=True)
digest=hashlib.sha256(binary.read_bytes()).hexdigest()
frozen=binary.parent/digest[:16]/binary.name
if frozen.is_file() and hashlib.sha256(frozen.read_bytes()).hexdigest()==digest:
    binary=frozen
registry=next(Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/📚*/🎛*/🗂*/🟦*.ts"))
bun=Path(sys.argv[2]).resolve(strict=True)
reference="import {rootCommandRegistryV1, renderRootCommandHelpV1} from "+json.dumps(str(registry),ensure_ascii=False)+";const r=rootCommandRegistryV1();console.log(JSON.stringify(r.commands.flatMap(c=>r.languages.map(l=>[c.id,l,renderRootCommandHelpV1(r,c.id,l)]))))"
pages=json.loads(subprocess.check_output([bun,"-e",reference]))
build_snapshots=json.loads(next(Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/📚*/🏗*/⚙*/🧪*/🧫*/📖*/🔣*.json")).read_bytes())["snapshots"]
pages=[(command,language,"\n".join(build_snapshots[language]["root"]) if command=="repo" else page) for command,language,page in pages]
workspace=next(Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/📚*/🎛*/🗂*/🔣*.json"))
language_first = "--language-last" not in sys.argv[3:]
def check(case):
    command,language,page,explicit=case
    args=[*(["./📜️script.ts"] if explicit else []),command,"--help"]
    args.insert(0 if language_first else len(args), "--lang="+language)
    env=dict(os.environ,SEMIO_REPO_PROFILE="1",SEMIO_LANGUAGE="de" if language=="en" else "en")
    result=subprocess.run([binary,*args],env=env,capture_output=True,timeout=90)
    events=[line.split("\t") for line in result.stderr.decode(errors="replace").splitlines()]
    return dict(command=command,explicit=explicit,language=language,exit=result.returncode,matches=result.stdout.decode()==page+"\n",
                native=[e[-1] for e in events if len(e)>=7 and e[2]=="cli.native.served"],runtime=any(len(e)>=3 and e[2]=="door.runtime" for e in events))
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
    results=list(pool.map(check,((*page, explicit) for page in pages for explicit in (False, True))))
report=dict(binary=hashlib.sha256(binary.read_bytes()).hexdigest(),registry=hashlib.sha256(workspace.read_bytes()).hexdigest(),results=results)
(generated/"routes"/f"workspace-help-{digest[:12]}-language-{'first' if language_first else 'last'}.json").write_text(json.dumps(report,indent=2))
for row in results:print(row,flush=True)
for row in results:
    assert row["exit"] == 0, row
    if row["explicit"] or row["command"] not in {"test","bench","micro-commit"}:
        assert row["matches"] and "workspace-help" in row["native"] and not row["runtime"], row
