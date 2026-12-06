"""🕰️ Check same-size source edits with restored mtimes in isolated Cargo targets."""
import json,os,subprocess,sys
from pathlib import Path
root=Path(__file__).parent/"🗑️generated/cargo-freshness-witness"
cargo=Path(sys.argv[1]).resolve(strict=True)
rustc=cargo.with_name("rustc")
root.mkdir(parents=True,exist_ok=True)
env=dict(os.environ,CARGO_HOME=str(root/"home"),RUSTC=str(rustc),RUSTC_WRAPPER="",RUSTC_WORKSPACE_WRAPPER="",CARGO_INCREMENTAL="0",CARGO_BUILD_JOBS="1")
for key in ("CARGO_BUILD_BUILD_DIR","CARGO_TARGET_DIR","CARGO_UNSTABLE_CHECKSUM_FRESHNESS","CARGO_ENCODED_RUSTFLAGS","RUSTFLAGS"):
 env.pop(key,None)
for mode in ("mtime","checksum"):
 source=root/mode
 (source/"src").mkdir(parents=True,exist_ok=True)
 (source/"Cargo.toml").write_text("[workspace]\n[package]\nname = \"freshness_probe\"\nversion = \"0.1.0\"\nedition = \"2021\"\n")
 code=source/"src/main.rs"
 code.write_text("fn main() { println!(\"AAAA\"); }\n")
 old=code.stat()
 target=root/(mode+"-target")
 args=[cargo,"build","--manifest-path",str(source/"Cargo.toml"),"--target-dir",str(target),"--offline","--verbose"]
 if mode=="checksum":args.append("-Zchecksum-freshness")
 def build():
  result=subprocess.run(args,cwd=Path.cwd().parent,env=env,capture_output=True,text=True,timeout=60)
  assert result.returncode==0,(mode,result.stderr)
  return result.stderr
 first=build()
 binary=target/"debug/freshness_probe"
 before=subprocess.check_output([binary],text=True).strip()
 code.write_text("fn main() { println!(\"BBBB\"); }\n")
 os.utime(code,ns=(old.st_atime_ns,old.st_mtime_ns))
 assert code.stat().st_size==old.st_size and code.stat().st_mtime_ns==old.st_mtime_ns
 second=build()
 after=subprocess.check_output([binary],text=True).strip()
 print(json.dumps({"mode":mode,"before":before,"after":after,"cargoStatus":[line.strip() for line in second.splitlines() if any(word in line for word in ("Fresh freshness_probe","Dirty freshness_probe","Compiling freshness_probe"))]},ensure_ascii=False),flush=True)
 assert before=="AAAA" and after==("AAAA" if mode=="mtime" else "BBBB")
