from pathlib import Path
import json, os, subprocess
root=Path.cwd()
ticket=Path(__file__).parent
out=(ticket/"🗑️generated"/"native-host-backtrace").resolve()
out.mkdir(parents=True,exist_ok=True)
case=Path(".cache/b/o/m/tests/e2885f2bbe3d7a8b08e328b9/2f9cd75b21676cf9")
original=next(case.glob("work/*subject-rust/📋️plan.json"))
plan=json.loads(original.read_text())
for key in ("workDir","outputDir","artifactDir"):
    path=out/key;path.mkdir(exist_ok=True);plan[key]=str(path)
plan["resultsPath"]=str(out/"results.jsonl")
path=out/"plan.json";path.write_text(json.dumps(plan,ensure_ascii=False))
host=(root/".cache/b/r/m/u/l/pd6105/t-ce555540/debug/host").resolve()
env={**os.environ,"RUST_BACKTRACE":"1","RUST_MIN_STACK":"67108864"}
result=subprocess.run([str(host),"--plan",str(path),"--out",plan["resultsPath"]],cwd=root,env=env,capture_output=True,text=True,timeout=90)
(out/"stdout.log").write_text(result.stdout)
(out/"stderr.log").write_text(result.stderr)
print("status",result.returncode,"results",Path(plan["resultsPath"]).exists())
print(result.stderr[-12000:])
