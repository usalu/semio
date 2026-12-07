"""🗣️ Exercise both public language spellings and compare workspace help with its sealed registry."""
from pathlib import Path
import json
import os
import subprocess
import sys

from release_subject import identify

binary,capture=map(Path,sys.argv[1:])
source=json.loads(capture.read_bytes())
assert identify(binary)["sourceDigest"]==source["rowsSha256"]
root=Path(source["physicalSource"])
cli=next(root.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli"))
vectors=json.loads(next(cli.glob("🧫*/🚪*/🔣️.json")).read_bytes())["vectors"]
if not any(row["id"]=="language-before-workspace-help" for row in vectors):
    print("This source predates workspace language-prefix dispatch.")
    sys.exit(0)
registry=json.loads(next(cli.parent.glob("📚*/🎛*/🗂*/🔣️.json")).read_bytes())
requirements={"none":"requiresNone","dependencies":"requiresDependencies","staged":"requiresStaged"}
cases=[("de","dev",["--lang=de","dev","--help"]),("en","examples",["--lang","en","examples","--help","--","--lang=de"])]
if any(cli.glob("🧫*/🚪*entrypoint/workspace-script-help.json")):
    cases.extend([("en","examples",["./📜️script.ts","examples","--help","--lang=en"]),("de","dev",["📜️script.ts","dev","-h","--lang=de"])])
if any(row["id"]=="language-before-router" for row in vectors):
    for child in registry["commands"]:
        if child["id"]=="repo":
            continue
        for language in registry["languages"]:
            cases.append((language,child["id"],["--lang",language,"./📜️script.ts",child["id"],"--help"]))
ticket=Path(__file__).resolve().parent
machine=ticket/"🗑️generated"/"language-proof-state"/source["rowsSha256"][:12]
machine.mkdir(parents=True,exist_ok=True)
short=ticket/("w"+format(os.getpid(),"x"))
assert len(str(short).encode("utf-16-le"))//2<=120
short.symlink_to(machine,target_is_directory=True)
try:
    for language,command,words in cases:
        child=next(row for row in registry["commands"] if row["id"]==command)
        def label(key):
            return registry["labels"][key][language]
        synopsis=child.get("synopsis",command+" [arguments]")
        expected=[command+" - "+child["summary"][language],"",label("usage")+":","  repo ./📜️script.ts "+synopsis,"",label("requires")+": "+label(requirements[child["requires"]])]
        for route in child.get("routes",[]):
            expected.append("  "+command+" "+" ".join(route["segments"])+": "+label(requirements[route["requires"]]))
        opposite="de" if language=="en" else "en"
        run=subprocess.run([binary,"--repo",str(root),*words],cwd=root,env=dict(os.environ,SEMIO_MACHINE_STATE_DIRECTORY=str(short),SEMIO_WORKSPACE_ROOT=str(root),SEMIO_LANGUAGE=opposite,SEMIO_REPO_PROFILE="1"),capture_output=True,timeout=90)
        assert run.returncode==0 and run.stdout.decode()=="\n".join(expected)+"\n",(words,run.returncode,run.stdout,run.stderr[-2400:])
        if any("workspaceHelp" in row for row in vectors):
            events=[line.split("\t") for line in run.stderr.decode(errors="replace").splitlines()]
            assert any(len(fields)>=7 and fields[2]=="cli.native.served" and fields[-1]=="workspace-help" for fields in events),(words,events[-30:])
        print(language,command,len(run.stdout),flush=True)
finally:
    if short.is_symlink() and short.resolve()==machine:
        short.unlink()
