#!/usr/bin/env python3
"""🧩️ Makes ab58's source copy for the compile set: a clone of sync-ready's source (read only) plus our patches. `prepare.py <new folder>`. A Rust or Cargo file that a patch does not fit stops the run; any other file is then taken from the live tree and patched."""
import json,pathlib,re,shutil,subprocess,sys

ports=pathlib.Path(__file__).resolve().parents[2]
live=next(folder for folder in ports.parents if (folder/"CLAUDE.md").is_file())
base=pathlib.Path("/private/tmp/claude-501/s/571118119844/scratchpad/c5")
order=["types/hardlink-count","types/lane-lines","holder-callers","holder-callers-rust","loose-areas","upload-policy","unread-is-not-free-rust","types/lower-bound"]
target=pathlib.Path(sys.argv[1])
if target.exists(): sys.exit("the target folder exists")
subprocess.run(["cp","-c","-R",str(base),str(target)],check=True)
refreshed=[]

def patch(file,text,*flags):
    return subprocess.run(["patch","-p1","-F0","-f","-s","-r","-",*flags],input=text.encode("utf-8"),cwd=target,capture_output=True).returncode==0

def fallback(area,path):
    if path.endswith(".rs") or path.split("/")[-1].startswith("Cargo."): sys.exit(f"{area}: does not fit {path}")
    (target/path).parent.mkdir(parents=True,exist_ok=True)
    if (live/path).is_file(): shutil.copy(live/path,target/path); refreshed.append(path)

for area in order:
    folder=ports/area
    if (folder/"hunks.json").is_file():
        for row in json.loads((folder/"hunks.json").read_text(encoding="utf-8")):
            path=row["path"]
            for attempt in (1,2):
                text=(target/path).read_bytes().decode("utf-8") if (target/path).is_file() else ""
                fits=True
                for old,new in row["hunks"]:
                    if new and text.count(new)==1 and (old in new or text.count(old)==0): continue
                    if text.count(old)!=1: fits=False; break
                    text=text.replace(old,new)
                if fits: (target/path).write_bytes(text.encode("utf-8")); break
                if attempt==2: sys.exit(f"{area}: does not fit {path}")
                fallback(area,path)
        continue
    whole=next(folder.glob("*.patch")).read_text(encoding="utf-8")
    for part in re.split(r"(?m)^(?=--- )",whole):
        found=re.search(r"(?m)^\+\+\+ (?:b/)?([^\t\n]+)",part)
        if not found: continue
        path=found.group(1)
        if path=="/dev/null": sys.exit(f"{area}: a removal needs a hand")
        if patch(path,part,"--dry-run","-R") and not part.startswith("--- /dev/null"): continue
        if patch(path,part,"--dry-run"): patch(path,part); continue
        if part.startswith("--- /dev/null") and (target/path).is_file(): continue
        fallback(area,path)
        if not patch(path,part,"--dry-run","-R"):
            if not patch(path,part): sys.exit(f"{area}: does not fit the live {path}")
print(f"prepared {target}; {len(refreshed)} non-Rust file(s) taken from the live tree")
for path in sorted(set(refreshed)): print("  "+path)
