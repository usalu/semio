"""⏱️ Compare bilingual public command startup on authenticated release binaries."""
from pathlib import Path
import json
import os
import statistics
import subprocess
import sys
import time
from release_subject import identify

candidate,baseline,capture,report=map(Path,sys.argv[1:])
source=json.loads(capture.read_bytes())
actors={"candidate":candidate,"baseline":baseline}
subjects={role:identify(binary) for role,binary in actors.items()}
assert subjects["candidate"]["sourceDigest"]==source["rowsSha256"]
root=Path(source["physicalSource"])
cli=next(root.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli"))
tree=json.loads(next(cli.glob("🧭*/*command-tree/root.json")).read_bytes())
messages=json.loads(next(cli.parent.glob("🚀*/*registry/🔣️.json")).read_bytes())["messages"]
operations=json.loads(next(cli.parent.glob("📚*/🏗*/⚙*operations/🔣️catalog.json")).read_bytes())["operations"]
refusals=json.loads(next(cli.parent.glob("📚*/🏗*/🚪*door/🔣️.json")).read_bytes())["texts"]["unknownCommand"]
env=dict(os.environ)
env.pop("SEMIO_REPO_PROFILE",None)
metrics={}
load_before=os.getloadavg() if hasattr(os,"getloadavg") else None
implicit_fixture=next(cli.glob("🧫*/🚪*/implicit-help.json"),None)
implicit=json.loads(implicit_fixture.read_bytes()) if implicit_fixture else []
for row in implicit:
    explicit=subprocess.run([candidate,*row["explicit"]],env=env,capture_output=True,check=True,timeout=10)
    direct=subprocess.run([candidate,*row["args"]],env=dict(env,SEMIO_REPO_PROFILE="1"),capture_output=True,check=True,timeout=10)
    assert explicit.stdout==direct.stdout and b"cli.fast.served" in direct.stderr,(row,direct.stderr)

for language in ["en","de"]:
    rows=[(r["usage"],r["summary"][language]) for r in tree]
    for key in ["helpDashboard","helpOsMcp"]:
        usage,summary=messages[key][language].split("   ",1)
        rows.append((usage,summary.lstrip()))
    width=max(len(usage) for usage,_ in rows)
    appendix="\n".join([messages["helpNative"][language],*[f"  {k:<{width}}  {v}" for k,v in rows]])+"\n"
    choices=", ".join(sorted({r["name"] for r in operations}|{usage.split()[0] for usage,_ in rows}))
    for action,code in [("--version",0),("--help",0),("absent-command",1),("",0)]:
        samples={role:[] for role in actors}
        reference={}
        first_launch={}
        for index in range(14):
            for role in (actors if index%2==0 else reversed(actors)):
                args=[str(actors[role]),"--lang="+language]+([action] if action else [])
                started=time.perf_counter_ns()
                run=subprocess.run(args,cwd=Path.cwd(),env=env,capture_output=True,timeout=10)
                elapsed=(time.perf_counter_ns()-started)/1e6
                assert run.returncode==code,(role,args,run.stderr)
                output=(run.stdout,run.stderr)
                if index:
                    assert output==reference[role],(role,args)
                    samples[role].append(elapsed)
                else:
                    reference[role]=output
                    first_launch[role]=elapsed
                    if role=="candidate":
                        if action in ("--help",""):assert run.stdout.decode().endswith(appendix)
                        elif action=="absent-command":
                            refusal=refusals[language].format(command=action,known=choices)+"\n"
                            assert not run.stdout and run.stderr.decode()==refusal,(action,language,run.stderr)
                        else:assert run.stdout.strip()
        metrics[language+" "+(action or "implicit-help")]={role:{"samples":len(values),"firstLaunchMs":first_launch[role],"samplesMs":values,"medianMs":statistics.median(values),"p95Ms":sorted(values)[-1]} for role,values in samples.items()}
report.write_text(json.dumps({"subjects":subjects,"metrics":metrics,"cwd":str(Path.cwd()),"loadBefore":load_before,"loadAfter":os.getloadavg() if load_before else None},indent=2))
print(json.dumps(metrics))
