from pathlib import Path
import os, subprocess, hashlib, shutil, json
root=Path(__file__).parent.resolve(); out=root/"🗑️generated"/"cargo-checksum-fixture"; shutil.rmtree(out,ignore_errors=True); out.mkdir(parents=True)
cargo=["repo","tools","exec","cargo","--light","--"]; rustc=["repo","tools","exec","rustc","--light","--"]; target=out/"target"; results=[]
for cut,value in [("a",1),("b",222)]:
 base=out/cut; pkg=base/"package"; src=pkg/"src"; src.mkdir(parents=True); (base/"external").mkdir(); (base/".cargo").mkdir()
 (base/".cargo/config.toml").write_text("[unstable]\nchecksum-freshness = true\n")
 (pkg/"Cargo.toml").write_text("[package]\nname = \"checksum-cut-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n")
 main=src/"main.rs";main.write_text("#[path = \"../../external/value.rs\"] mod value; fn main() { println!(\"{}\", value::VALUE); }\n")
 external=base/"external/value.rs";external.write_text(f"pub const VALUE: u32 = {value};\n")
 for f in [main,external,pkg/"Cargo.toml",base/".cargo/config.toml"]: os.utime(f,(1000000000,1000000000))
 env={k:v for k,v in os.environ.items() if not k.startswith("CARGO_") and not k.startswith("RUST") and not k.startswith("SEMIO_")};env.update({"CARGO_TARGET_DIR":str(target),"CARGO_LOG":"cargo::core::compiler::fingerprint=debug","RUSTUP_TOOLCHAIN":"nightly-2026-07-20","CARGO_INCREMENTAL":"0"})
 run=subprocess.run(cargo+["build","--offline","--message-format=json"],cwd=pkg,env=env,text=True,capture_output=True,check=True); (out/(cut+"-cargo.stderr")).write_text(run.stderr);(out/(cut+"-cargo.jsonl")).write_text(run.stdout)
 artifact=next(json.loads(line) for line in run.stdout.splitlines() if line.startswith("{") and json.loads(line).get("reason")=="compiler-artifact" and json.loads(line).get("executable")); exe=Path(artifact["executable"]);actual=subprocess.check_output([exe],text=True).strip();direct=out/("direct-"+cut);subprocess.run(rustc+[str(main),"-o",str(direct)],cwd=pkg,env=env,check=True);expected=subprocess.check_output([direct],text=True).strip();results.append({"cut":cut,"fresh":artifact["fresh"],"cargo":actual,"direct":expected,"sourceSha256":hashlib.sha256(external.read_bytes()).hexdigest()})
print(json.dumps(results,indent=2));(out/"results.json").write_text(json.dumps(results,indent=2));assert all(r["cargo"]==r["direct"] for r in results),"Cargo differs from direct rustc";assert results[1]["fresh"] is False,"changed second cut unexpectedly fresh"
