"""🧪 Exercise a released native test plan, resident worker, and bilingual public Inputs."""
from pathlib import Path
import argparse
import json
import subprocess
import sys
from release_subject import identify

parser=argparse.ArgumentParser(description=__doc__)
for name in ("binary","capture","build_log","baseline_log","baseline_measurement","volume","bun","dependencies"):
    parser.add_argument(name,type=Path)
args=parser.parse_args()
ticket=Path(__file__).resolve().parent
routes=ticket/"🗑️generated/routes"
source=json.loads(args.capture.read_bytes())
assert identify(args.binary)["sourceDigest"]==source["rowsSha256"]
cut=source["cut"]
baseline=args.baseline_log if args.baseline_log.with_name("release-source.json").is_file() else Path(args.baseline_log.open().readline().strip())
commands=[
    ("startup-public","measure-control-plane-startup.py",[args.binary,baseline,args.capture,routes/(cut+"-public-startup.json")]),
    ("workspace-language-public","qualify-workspace-language.py",[args.binary,args.capture]),
    ("partial-plan-public","verify-public-partial-test-plan.py",[args.binary,baseline,Path.cwd(),routes/(cut+"-partial-plan-public.json")]),
    ("suite-overlap-public","verify-public-native-suite-overlap.py",[args.binary,args.capture,routes/"tool-report-test-file-current.json"]),
    ("resident-release-measurement","measure-published-resident-release.py",[args.binary,args.build_log,args.capture,"--baseline-release",baseline,"--baseline-measurement",args.baseline_measurement]),
    ("resident-inputs-public","run-resident-inputs-public.py",[args.binary,args.volume,args.bun,args.dependencies,cut+"-release"]),
]
failed=[]
for label,script,arguments in commands:
    output=routes/(cut+"-"+label+(".json" if label=="resident-release-measurement" else ".log"))
    with output.open("wb") as stdout, (routes/(cut+"-"+label+".stderr")).open("wb") as stderr:
        code=subprocess.run([sys.executable,ticket/script,*arguments],stdout=stdout,stderr=stderr).returncode
    print(f"{label} exit {code}",flush=True)
    if code:failed.append(label)
sys.exit(bool(failed))
