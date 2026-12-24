"""🔒️ Copies the refreshed Cargo.lock files of a stage into the live tree where the live file still equals the base the stage recorded. Locks named in packages/held-locks.txt are kept back. Usage: apply-locks.py <stage>"""
import hashlib,json,os,pathlib,subprocess,sys
stage=pathlib.Path(sys.argv[1]).resolve()
root=pathlib.Path(subprocess.check_output(["git","-C",os.path.dirname(os.path.abspath(__file__)),"rev-parse","--show-toplevel"],text=True).strip())
digest=lambda path:hashlib.sha256(path.read_bytes()).hexdigest()
written=same=0;changed=[]
held=set((pathlib.Path(__file__).resolve().parent/"packages/held-locks.txt").read_text().split("\n"))
for name,base in json.loads((stage/"stage.json").read_text())["bases"].items():
    source,live=stage/"tree"/name,root/name
    if not name.endswith("Cargo.lock") or not source.exists(): continue
    if name in held or "/🎥️shooting/" in name: print("held back",name);continue
    if not live.exists(): changed.append(name+" (absent)");continue
    now=digest(live)
    if now==digest(source): same+=1
    elif now==base:
        part=live.with_name("Cargo.lock.part");part.write_bytes(source.read_bytes());os.replace(part,live);written+=1
    else: changed.append(name)
print("written",written,"already current",same,"skipped because the live file changed",len(changed));print(*changed,sep="\n")
