from pathlib import Path
import hashlib, json, os, re, runpy, socket, stat, subprocess, sys, time
here=Path(__file__).resolve().parent
generated=here/"🗑️generated"
CUT="c12174b71443db423bf7cdb070ee0ae3bc9b7e839cb022840e79a4dbe0db20a0"
attempt="hub-held-c121-dec17"

def ensure_ports(ports):
 for port in ports:
  with socket.socket() as sock: sock.bind(("127.0.0.1",port))


def verify_closed_owners(owners, port=8789, extra_pids=()):
 latest=0
 observed=[]
 for directory,expected in owners:
  receipt=directory/"owner.exit"
  if int(receipt.read_text())!=expected:
   raise RuntimeError("previous owner exit mismatch")
  closed=receipt.stat().st_mtime
  latest=max(latest,closed)
  observed.append((int((directory/"owner.pid").read_text()),closed))
 observed.extend((pid,latest) for pid in extra_pids)
 for pid,closed in observed:
  result=subprocess.run(("/bin/ps","-p",str(pid),"-o","lstart="),capture_output=True,encoding="utf-8",env={**os.environ,"LC_ALL":"C"},timeout=5)
  if result.returncode==1 and not result.stdout.strip():
   continue
  if result.returncode or not result.stdout.strip():
   raise RuntimeError("previous process birth could not be verified")
  born=time.mktime(time.strptime(result.stdout.strip(),"%a %b %d %H:%M:%S %Y"))
  if born<=closed:
   raise RuntimeError("previous owner process still exists")
 with socket.socket() as sock:
  sock.settimeout(1)
  if sock.connect_ex(("127.0.0.1",port))==0:
   raise RuntimeError("Hub port occupied")


def main():
 args=sys.argv[1:]
 cut_args=[arg for arg in args if arg.startswith("--scheduler-cut=")]
 holder_args=[arg for arg in args if arg.startswith("--scheduler-holder=")]
 if len(cut_args)>1 or len(holder_args)>1 or bool(cut_args)!=bool(holder_args):
  raise ValueError("one exact scheduler digest and live holder required")
 flags=set(args)-set(cut_args)-set(holder_args)
 if flags-{"--warm-retry","--warm-retry-promoted","--retry-after-parse","--retry-after-products-queue","--after-image-restore","--preflight"} or {"--warm-retry","--warm-retry-promoted"}<=flags:
  raise ValueError("invalid retained launch flags")
 promoted="--warm-retry-promoted" in flags
 after_parse="--retry-after-parse" in flags
 after_queue="--retry-after-products-queue" in flags
 new_scheduler=bool(cut_args)
 restored="--after-image-restore" in flags
 if after_parse and not promoted:
  raise ValueError("parser retry requires the promoted path")
 if after_queue and not after_parse:
  raise ValueError("Products queue retry requires the previous parser attempt")
 if new_scheduler and not after_queue:
  raise ValueError("scheduler retry requires the previous queue attempt")
 if restored and not new_scheduler:
  raise ValueError("restored Rust retry requires the matching retained scheduler")
 warm=promoted or "--warm-retry" in flags
 run_attempt=attempt+("-warm-promoted" if promoted else "-warm" if warm else "")
 if after_parse:
  run_attempt+="-parser"
 if after_queue:
  run_attempt+="-current"
 if new_scheduler:
  run_attempt+="-scheduler"
 if restored:
  run_attempt+="-restored"
 trace=generated/("hub-unit-stage-"+run_attempt.removeprefix("hub-")+".txt")
 ensure=verify_closed_owners if restored else runpy.run_path(str(here/"hub-expanded-retry.py"))["ensure_previous"]
 ensure(((generated/"hub-repaired-local-trace-dec16-owner",130),(generated/"hub-expanded-trace-dec16-owner",75),(generated/"hub-expanded-retry-dec16-owner",1),(generated/"hub-held-cut-dec17-owner",1),(generated/"hub-held-cut-retry-dec17-owner",75),(generated/"hub-held-cut-second-dec17-owner",1),(generated/"hub-held-cut-third-dec17-owner",1),(generated/"hub-held-cut-fourth-dec17-owner",1),(generated/"hub-held-cut-diagnostic-dec17-owner",1),(generated/"hub-held-cut-fifth-dec17-owner",1),(generated/"hub-held-cut-sixth-dec17-owner",1),(generated/"hub-held-cut-seventh-dec17-owner",1)),extra_pids=(6076,6077,6102,8233,43599,61063,69727,72967,86641,87800,89732,91391,94476,98330,6816))
 ensure_ports((8791,6084))
 os.kill(29220,0)
 rows=Path("/Users/ueli/.lv/o/3f08/c/c12174b71443/.snapshot.rows")
 if hashlib.sha256(rows.read_bytes()).hexdigest()!=CUT: raise RuntimeError("held source digest mismatch")
 scheduler_cut=cut_args[0].partition("=")[2] if new_scheduler else "ddb5623e9f508a32c34cd84bfc80f428a3c12a0b61b7405257850a1f977c675c"
 holder=holder_args[0].partition("=")[2] if new_scheduler else "63057"
 if not re.fullmatch("[a-f0-9]{64}",scheduler_cut) or not re.fullmatch("[1-9][0-9]{0,8}",holder):
  raise ValueError("exact scheduler digest and positive holder required")
 os.kill(int(holder),0)
 scheduler_rows=Path("/Users/ueli/.lv/o/3f08/c")/scheduler_cut[:12]/".snapshot.rows"
 if hashlib.sha256(scheduler_rows.read_bytes()).hexdigest()!=scheduler_cut: raise RuntimeError("held scheduler digest mismatch")
 if warm:
  ensure(((generated/(attempt+"-owner"),143),),extra_pids=(22805,25012,27402,28700))
  if promoted:
   ensure(((generated/(attempt+"-warm-owner"),1),),extra_pids=(21279,))
  if after_parse:
   ensure(((generated/(attempt+"-warm-promoted-owner"),1),),extra_pids=(23072,))
  if after_queue:
   ensure(((generated/(attempt+"-warm-promoted-parser-owner"),143),),extra_pids=(25551,))
  if new_scheduler:
   ensure(((generated/(attempt+"-warm-promoted-parser-current-owner"),1),),extra_pids=(30964,))
  workspace=here.parents[6]
  cache=workspace/".cache/b"
  rust=cache/"r"
  expected_device=16777259
  if restored:
   verify_checkpoint=runpy.run_path(str(here/"prove-restored-rust-custody.py"))["verify_checkpoint"]
   expected_device=verify_checkpoint()["mount"][0]
  canonical_lane=rust/"m/u/l/qc2bbd7"
  if not canonical_lane.exists():
   if restored:
    raise RuntimeError("verified restored lane is no longer canonical")
   if rust.exists() or rust.is_symlink():
    placeholder=rust.lstat()
    if not stat.S_ISDIR(placeholder.st_mode) or (placeholder.st_dev,placeholder.st_ino)!=(16777233,398209275) or {p.name for p in rust.iterdir()}!={"fixed.dir","image.json","m","v"}:
     raise RuntimeError("empty Rust placeholder custody changed")
    for name,inode in (("m",398209277),("v",398209276)):
     p=rust/name
     facts=p.lstat()
     if not stat.S_ISDIR(facts.st_mode) or (facts.st_dev,facts.st_ino)!=(16777233,inode) or any(p.iterdir()):
      raise RuntimeError("empty Rust placeholder changed")
    for name,inode,digest in (("fixed.dir",398209280,"e352c318386d01c73212a73de9c9f3ad928df3660c93905fdc1ccdea79b1d2be"),("image.json",398209283,"47be019bcb8c66ecc9e5c1cf1354af48b91d95b3f761c9ec072b00860ecc6fea")):
     p=rust/name
     facts=p.lstat()
     if not stat.S_ISREG(facts.st_mode) or (facts.st_dev,facts.st_ino,facts.st_nlink)!=(16777233,inode,1) or hashlib.sha256(p.read_bytes()).hexdigest()!=digest:
      raise RuntimeError("empty Rust placeholder receipt changed")
   rust=cache/"birth-4acf58f48a8e4a03b4accc09"
  if not restored:
   envelope=rust.lstat()
   backing=(rust/"fixed.dmg").lstat()
   mount=(rust/"m").lstat()
   receipt=hashlib.sha256((rust/"image.json").read_bytes()).hexdigest()
   if not stat.S_ISDIR(envelope.st_mode) or (envelope.st_dev,envelope.st_ino)!=(16777233,393100214) or receipt!="9444d6889ea4b7ce9ec9f4e8f23b6d20dd162a27532c9fe7c8edf9a17a37284e" or not stat.S_ISREG(backing.st_mode) or (backing.st_dev,backing.st_ino,backing.st_size,backing.st_nlink)!=(16777233,393100233,20400087040,1) or not stat.S_ISDIR(mount.st_mode) or (mount.st_dev,mount.st_ino)!=(16777259,2):
    raise RuntimeError("original Rust envelope identity changed")
  lane=rust/"m/u/l/qc2bbd7"
  facts=lane.lstat()
  product=json.loads((lane/"product.json").read_text())
  lease=json.loads((lane/"lane.json").read_text())
  if not stat.S_ISDIR(facts.st_mode) or (facts.st_dev,facts.st_ino)!=(expected_device,2540922) or product.get("key")!="c2bbd7f46d435880fd254c50a7b866877fe0d331c03551b094a5c1bb4955c0f3" or lease.get("holdUntilMs",0)<=time.time()*1000 or any((lane/"v").iterdir()):
   raise RuntimeError("warm compiler lane custody changed")
  modules=(workspace/"node_modules").resolve(strict=True)
  toml=json.loads((modules/"@iarna/toml/package.json").read_text())
  if workspace/".cache/b/d/m/j" not in modules.parents or toml.get("version")!="2.2.5":
   raise RuntimeError("managed dependency generation is not ready")
  if "--preflight" in flags:
   print("Warm retained Hub preflight verified:",rust.name)
   return
  trace.touch(mode=0o600,exist_ok=False)
 elif "--preflight" in flags:
  raise ValueError("preflight requires warm retry")
 if not stat.S_ISREG(trace.lstat().st_mode): raise ValueError("regular trace file required")
 os.environ["S_HUB_SCHEDULER_CUT"]=scheduler_cut
 os.environ["SEMIO_UNIT_CACHE_STAGE_TRACE"]=str(trace)
 os.environ["SEMIO_DIAGNOSTICS"]="timing"
 os.environ["SEMIO_REPO_PROFILE"]="json"
 os.environ["SEMIO_UNIT_CACHE_REMOTE"]="off"
 if promoted:
  os.environ.pop("SEMIO_REPO_SEAL",None)
  os.environ["SEMIO_UNIT_CACHE"]="off"
 os.environ["S_HUB_EXACT_SOURCE_CUT"]=CUT
 sys.argv=[str(here/"hub-user-route-supervisor.py"),run_attempt]
 runpy.run_path(sys.argv[0],run_name="__main__")

if __name__=="__main__": main()
