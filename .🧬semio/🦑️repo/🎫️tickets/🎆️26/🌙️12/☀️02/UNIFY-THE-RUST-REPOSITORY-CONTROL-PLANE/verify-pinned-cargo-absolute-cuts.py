"""🧭 Compare immutable cuts when Rust dep-info contains an absolute included source."""
from pathlib import Path
import hashlib,json,os,subprocess,sys
root=(Path(__file__).parent/"🗑️generated/cargo-absolute-cuts").resolve();root.mkdir(parents=True,exist_ok=True)
cargo=Path(sys.argv[1]).resolve(strict=True)
env=dict(os.environ,CARGO_HOME=str(root/"home"),RUSTC=str(cargo.with_name("rustc")),RUSTC_WRAPPER="",RUSTC_WORKSPACE_WRAPPER="",CARGO_INCREMENTAL="0",CARGO_BUILD_JOBS="1")
for key in ("CARGO_BUILD_BUILD_DIR","CARGO_TARGET_DIR","CARGO_UNSTABLE_CHECKSUM_FRESHNESS","CARGO_ENCODED_RUSTFLAGS","RUSTFLAGS"):env.pop(key,None)
for label in ("AAAA","BBBB"):
 cut=root/("cut-"+label);(cut/"p/src").mkdir(parents=True,exist_ok=True)
 (cut/"p/Cargo.toml").write_text("[workspace]\n[package]\nname = \"absolute_cut_probe\"\nversion = \"0.1.0\"\nedition = \"2021\"\n")
 (cut/"p/src/main.rs").write_text("include!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../shared.rs\"));\nfn main(){println!(\"{}\", WORD);}\n")
 (cut/"shared.rs").write_text("const WORD: &str = \""+label+"\";\n")
 for file in (cut/"p/src/main.rs",cut/"shared.rs"):os.utime(file,(1000000000,1000000000))
for mode in ("mtime","checksum"):
 target=root/(mode+"-target")
 for label in ("AAAA","BBBB"):
  cut=root/("cut-"+label);args=[cargo,"build","--offline","--verbose","--manifest-path",str(cut/"p/Cargo.toml"),"--target-dir",str(target)]
  if mode=="checksum":args.append("-Zchecksum-freshness")
  result=subprocess.run(args,cwd=Path.cwd().parent,env=env,capture_output=True,text=True,timeout=60)
  assert result.returncode==0,(mode,label,result.stderr)
  binary=target/"debug/absolute_cut_probe";out=subprocess.check_output([binary],text=True).strip()
  dep=next((target/"debug/.fingerprint").rglob("dep-bin-absolute_cut_probe")).read_bytes()
  assert out=="AAAA" and str(root/"cut-AAAA/p/../shared.rs").encode() in dep
  print(json.dumps({"mode":mode,"cut":label,"output":out,"cargo":[x.strip() for x in result.stderr.splitlines() if "absolute_cut_probe v" in x],"absoluteOldPath":str(root/"cut-AAAA/p/../shared.rs").encode() in dep,"absoluteCurrentPath":str(cut/"p/../shared.rs").encode() in dep},ensure_ascii=False),flush=True)
 assert all((root/("cut-"+x)/"shared.rs").read_text()=="const WORD: &str = \""+x+"\";\n" for x in ("AAAA","BBBB"))
