"""🧾 Compare ordinary public requests with the independently executed command implementation."""
import argparse, json, os, subprocess, sys
from pathlib import Path
from release_subject import identify

ticket=Path(__file__).resolve().parent
parser=argparse.ArgumentParser()
parser.add_argument("candidate",type=Path)
parser.add_argument("reference",type=Path)
parser.add_argument("checkout",type=Path)
parser.add_argument("report",type=Path)
args=parser.parse_args()
root=args.checkout.resolve()
domain=next(root.glob("🧰️framework/*/*repo/*/*library/*build/*test-file"))
fixture=json.loads((domain/"🧪️tests/native-table-ownership.json").read_bytes())
helper=fixture["publicHelper"]["file"]
orphan=fixture["mixedOracles"]["orphan"]
uncompiled=fixture["uncompiledCargo"]
admitted=fixture["mixedOracles"]["admitted"]
subjects={}
for role,actor in [("reference",args.reference),("candidate",args.candidate)]:
    subject=identify(actor)
    answers={}
    for language in ("en","de"):
        argv=[str(actor),"--repo",str(root),"--lang="+language,"test-file","--dry-run","--json","--",helper,orphan,uncompiled,admitted]
        result=subprocess.run(argv,cwd=root,env={**os.environ,"SEMIO_REPO_PROFILE":"1"},capture_output=True,text=True,timeout=90)
        lines=result.stderr.splitlines()
        notes=[line for line in lines if any(file in line for file in (helper,orphan,uncompiled)) and not line.startswith("#")]
        plan=json.loads(result.stdout)
        assert result.returncode==2 and [row["file"] for row in plan["files"]]==[admitted],(role,language,result.returncode,plan)
        assert len(notes)==3 and all(path in note for path,note in zip([helper,orphan,uncompiled],notes)),(role,language,notes)
        native=any("\tcli.native.served\t" in line and line.endswith("\ttest-file") for line in lines)
        answers[language]={"plan":plan,"diagnostics":notes,"exit":result.returncode,"native":native}
    subjects[role]={"actor":subject,"answers":answers}
args.report.write_text(json.dumps(subjects,ensure_ascii=False,indent=2))
for language in ("en","de"):
    reference=subjects["reference"]["answers"][language]
    candidate=subjects["candidate"]["answers"][language]
    assert not reference["native"] and candidate["native"],(language,reference["native"],candidate["native"])
    assert all(reference[k]==candidate[k] for k in ("plan","diagnostics","exit")),language
print("Both public languages matched, including the native route, partial plan and diagnostics.")
