"""Applies the idle-override draft (resident services do not count as ours running) after LANDED: patches 1-5 are checked with `patch --dry-run` first and written only when all apply (`--dry` stops after the check); then the new vectors are copied. The Rust twin of the rule (`📏️decision/🎫️queue/🦀️.rs`) is NOT part of this draft yet."""
import glob,os,shutil,subprocess,sys
HERE=os.path.dirname(os.path.abspath(__file__))
HC="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/"
rows=[(os.path.join(HERE,name),HC+open(os.path.join(HERE,name),encoding="utf-8").readline()[4:].split("\t")[0].strip()) for name in sorted(os.listdir(HERE)) if name.endswith(".patch")]
def run(patch,target,dry):return subprocess.run(["patch"]+(["--dry-run"] if dry else [])+["-s","-N",target,patch],capture_output=True,text=True)
bad=[(target,done.stdout+done.stderr) for patch,target in rows for done in [run(patch,target,True)] if done.returncode!=0]
if bad:
    for target,text in bad:print("DOES NOT APPLY",target,text[:300])
    sys.exit(1)
if "--dry" in sys.argv:print("all",len(rows),"patches apply cleanly");sys.exit(0)
for patch,target in rows:assert run(patch,target,False).returncode==0,target
dest=HC+"🧪️tests/🛎️service-override/";os.makedirs(dest,exist_ok=True)
for name in os.listdir(os.path.join(HERE,"new")):shutil.copyfile(os.path.join(HERE,"new",name),dest+name)
print("applied",len(rows),"patches and the vectors")
