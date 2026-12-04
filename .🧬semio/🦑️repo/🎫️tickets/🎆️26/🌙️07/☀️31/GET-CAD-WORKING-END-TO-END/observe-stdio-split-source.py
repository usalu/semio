"""🔎 Observe only the exact pending Stdio successor held snapshot; never launch a build."""
from pathlib import Path
import hashlib,json,os,re,subprocess,time
ROOT=Path.cwd().resolve()
HERE=Path(__file__).resolve().parent
OUT=HERE/"🗑️generated"
LOG=OUT/"stdio-registration-source-bound-after-unlinked-original.log"
RECEIPT=OUT/"stdio-registration-split-held-source.json"
OWNER=78856
BASE=Path("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️apps")
PATHS=(BASE/"✏️editors/🦀️.rs",BASE/"✏️editors/📦️packages/🦀️rust/Cargo.toml",BASE/"👁️viewers/🦀️.rs",BASE/"👁️viewers/📦️packages/🦀️rust/Cargo.toml",Path("🌎️hub/Cargo.lock"))

def sha(path):
 return hashlib.sha256(path.read_bytes()).hexdigest()

def birth(pid):
 result=subprocess.run(["ps","-o","lstart=","-p",str(pid)],capture_output=True,text=True,timeout=5)
 if result.returncode!=0 or not result.stdout.strip():raise ValueError("owner process missing")
 return result.stdout.strip()

def witness_from_log(text):
 lines=text.splitlines()
 if not lines or not lines[0].startswith(f"Owner PID {OWNER}; awaiting "):raise ValueError("incorrect owner header")
 witnesses=[line.removeprefix("Held snapshot witness ") for line in lines if line.startswith("Held snapshot witness ")]
 if len(witnesses)>1:raise ValueError("ambiguous held witnesses")
 return None if not witnesses else json.loads(witnesses[0])

def attest(witness,expected,owner_birth,log_identity):
 if birth(OWNER)!=owner_birth:raise ValueError("successor owner identity changed")
 state=LOG.stat()
 if (state.st_dev,state.st_ino)!=log_identity:raise ValueError("successor log identity changed")
 root=Path(witness["sourceRoot"]).resolve(strict=True)
 receipt_path=root.with_name(root.name+".receipt.json");owner_path=root.with_name(root.name+".lock")/"owner"
 receipt_bytes=receipt_path.read_bytes();receipt=json.loads(receipt_bytes);lease=owner_path.read_text().strip();full=witness["fullSnapshot"]
 if (not re.fullmatch(r"sha256:[0-9a-f]{64}",full) or receipt.get("digest")!=full or receipt.get("consistent") is not True or Path(receipt.get("snapshotRoot","")).resolve()!=root or Path(receipt.get("liveRoot","")).resolve()!=ROOT or hashlib.sha256(receipt_bytes).hexdigest()!=witness["snapshotReceiptSha256"] or not lease.isdecimal() or int(lease)!=witness["leaseOwner"]):raise ValueError("held snapshot receipt mismatch")
 lease_birth=birth(int(lease));observed={str(p):sha(root/p) for p in PATHS}
 if observed!=expected:raise ValueError("held split files differ from original live source")
 if ({str(p):sha(root/p) for p in PATHS}!=observed or birth(OWNER)!=owner_birth or birth(int(lease))!=lease_birth or owner_path.read_text().strip()!=lease or receipt_path.read_bytes()!=receipt_bytes):raise ValueError("held source or lease changed")
 if (LOG.stat().st_dev,LOG.stat().st_ino)!=log_identity:raise ValueError("successor log identity changed")
 return {"version":1,"ownerPid":OWNER,"ownerBirth":owner_birth,"snapshot":full,"snapshotRoot":str(root),"snapshotReceiptSha256":witness["snapshotReceiptSha256"],"leaseOwner":int(lease),"leaseBirth":lease_birth,"sources":observed}

def main():
 if RECEIPT.exists():raise ValueError("exclusive receipt already exists")
 owner_birth=birth(OWNER);stat=LOG.stat();identity=(stat.st_dev,stat.st_ino);expected={str(p):sha(ROOT/p) for p in PATHS}
 deadline=time.monotonic()+8*3600
 while time.monotonic()<deadline:
  if birth(OWNER)!=owner_birth:raise ValueError("successor retired before source witness")
  stat=LOG.stat()
  if (stat.st_dev,stat.st_ino)!=identity:raise ValueError("successor log changed")
  witness=witness_from_log(LOG.read_text(encoding="utf-8"))
  if witness is not None:
   proof=attest(witness,expected,owner_birth,identity)
   with RECEIPT.open("x",encoding="utf-8") as file:json.dump(proof,file,ensure_ascii=False,indent=2);file.write("\n");file.flush();os.fsync(file.fileno())
   print("Observed exact successor source",proof["snapshot"],flush=True);return 0
  time.sleep(5)
 raise TimeoutError("successor source witness timeout")

if __name__=="__main__":raise SystemExit(main())
