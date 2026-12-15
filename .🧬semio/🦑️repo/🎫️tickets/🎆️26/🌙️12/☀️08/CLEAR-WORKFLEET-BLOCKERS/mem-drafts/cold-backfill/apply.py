"""Applies the cold-start backfill draft to the live tree after LANDED: every patch is checked with `patch --dry-run` first, nothing is written unless all apply; `--dry` stops after the check."""
import json,os,shutil,subprocess,sys
HERE=os.path.dirname(os.path.abspath(__file__))
M=json.load(open(os.path.join(HERE,"manifest.json"),encoding="utf-8"))
def run(row,dry):
    target=M["root"]+row["file"]
    return subprocess.run(["patch"]+(["--dry-run"] if dry else [])+["-s","-N",target,os.path.join(HERE,"patches",row["patch"])],capture_output=True,text=True)
bad=[(row["file"],done.stdout+done.stderr) for row in M["patches"] for done in [run(row,True)] if done.returncode!=0]
if bad:
    for file,text in bad:print("DOES NOT APPLY",file,text[:300])
    sys.exit(1)
if "--dry" in sys.argv:
    print("all",len(M["patches"]),"patches apply cleanly");sys.exit(0)
for row in M["patches"]:
    done=run(row,False)
    assert done.returncode==0,row["file"]
for row in M["new"]:
    target=M["root"]+row["to"];os.makedirs(os.path.dirname(target),exist_ok=True);shutil.copyfile(os.path.join(HERE,row["from"]),target)
print("applied",len(M["patches"]),"patches and",len(M["new"]),"new files")
