"""📦 Freeze and qualify the real CLI from the admitted inventory build."""
from pathlib import Path
import hashlib,json,os,shutil,subprocess,sys,time
t=Path(__file__).parent;g=t/"🗑️generated";r=g/"routes";log=g/(sys.argv[1] if len(sys.argv)>1 else "small-pattern-cli.log")
end=time.monotonic()+2400
while time.monotonic()<end:
    if log.exists():
        tail=log.read_bytes()[-4000:].decode(errors="replace")
        if "error: could not compile" in tail:raise RuntimeError(tail[-500:])
        if "Finished `dev` profile" in tail:break
    time.sleep(2)
else:raise TimeoutError("admitted build receipt pending")
src=g/"entry/debug/repo"
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
before=json.loads((r/"grouped-folder-source-witness.json").read_bytes())
assert all(sha(Path(p))==value for p,value in before.items())
digest=sha(src);binary=g/"cs"/("inventory-"+digest[:12])/"repo";binary.parent.mkdir(parents=True,exist_ok=True)
if not binary.exists():shutil.copy2(src,binary)
assert sha(binary)==digest
(r/"combined-inventory-actor.json").write_text(json.dumps(dict(binary=str(binary),sha256=digest),indent=2))
print(binary,digest,flush=True)
prior=g/"cs/opacity-41cf41db1da4/repo"
for command in ([t/"verify-bundle-inventory-identities.py",prior,binary],[t/"verify-full-checkout-tree.py",binary,"combined-inventory","qzxvjkqp"]):
    subprocess.run([sys.executable,*command],check=True)
