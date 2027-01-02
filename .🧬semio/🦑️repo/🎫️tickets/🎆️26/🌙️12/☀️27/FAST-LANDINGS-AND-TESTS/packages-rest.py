#!/usr/bin/env python3
"""📦️ packages-rest.py <stage> | test: while `~/.local/share/semio/fast-landings/packages-rest.txt` is there, no stage with a lock or package file is lifted, opening stages included: each such file makes the running Macs install anew (3.9 GB on g1-m21 at 20:22 on 1 January 2027, which stood still eleven minutes later). Exit 1: rests. One that seems unavoidable is rung to the coordinating session, which takes the file away or says yes for the one sum: a line `yes <whole sum>` in it.
@see clear-new-files.py, clear-for-landing.sh"""
import json,os,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");F=S+"fast-landings/packages-rest.txt";NAMES={"Cargo.toml","Cargo.lock","package.json","bun.lock","bun.lockb","package-lock.json","pyproject.toml","uv.lock","requirements.txt","Package.swift","Package.resolved","Directory.Packages.props","packages.lock.json","go.mod","go.sum","rust-toolchain.toml"}
def heavy(paths):return sorted(p for p in paths if p.rsplit("/",1)[-1] in NAMES or p.endswith(".csproj"))
def rests(paths,text,sum_):
    """⚖️ text: of the resting file, None when it is not there. What holds the stage."""
    return [] if text is None or any(l.split()[:2]==["yes",sum_] for l in text.split("\n")) else heavy(paths)
def test():
    a=["x/Cargo.toml","y/a.rs","p/package.json"];assert rests(a,None,"s")==[] and rests(a,"why\n","s")==["p/package.json","x/Cargo.toml"] and rests(a,"why\nyes s\n","s")==[] and rests(a,"yes t","s") and rests(["y/a.rs","b/mypackage.json"],"why","s")==[] and heavy(["a/b.csproj"]);print("passes")
def main(n):
    d=json.load(open(S+n+"/stage.json",encoding="utf8"));t=open(F,encoding="utf8").read() if os.path.lexists(F) else None
    r=rests([*d["bases"],*(d.get("deletes") or [])],t,subprocess.run([sys.executable,"-I",os.path.dirname(os.path.abspath(__file__))+"/stage-sum.py",n],capture_output=True,text=True).stdout.split(" ")[0])
    if r:print(f"PACKAGES REST, ring the coordinating session if it cannot wait: {len(r)} lock or package files in {n}, first {r[0][-80:]} | {t.strip().splitlines()[0][:160]}")
    return 1 if r else 0
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(sys.argv[1]) if len(sys.argv)==2 else __doc__)
