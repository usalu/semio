from pathlib import Path
import json,subprocess,sys
root=Path(__file__).parent.resolve();workspace=Path.cwd().resolve();out=root/'🗑️generated'/'jpeg-original-law';out.mkdir(parents=True,exist_ok=True)
def toml(path):return json.dumps(str(path.resolve()),ensure_ascii=False)
deps={'semio-framework-job':('🧰️framework/🔨️modules/🧵️job/📦️packages/🦀️rust',['testkit']),'semio-framework-value':('🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust',[]),'semio-framework-pixels-jpeg':('🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/📦️packages/🦀️rust',[]),'semio-framework-async':('🧰️framework/🔨️modules/⏳️async/📦️packages/🦀️rust',[])}
lines=['[package]','name = "jpeg-original-law-ticket"','version = "0.1.0"','edition = "2021"','[workspace]','[[test]]','name = "jpeg-original-law"','path = '+toml(root/'jpeg-framework-original-law.rs'),'[dependencies]','serde_json = "1.0.149"']
for name,(path,features) in deps.items():
 p=workspace/path;assert (p/'Cargo.toml').exists(),p
 lines.append(name+' = { path = '+toml(p)+((', features = '+json.dumps(features)) if features else '')+' }')
manifest=out/'Cargo.toml';manifest.write_text('\n'.join(lines)+'\n')
r=subprocess.run(['rustup','run','stable','rustfmt','--edition','2021','--emit','stdout',str(root/'jpeg-framework-original-law.rs')],capture_output=True,text=True);(out/'rustfmt-output.rs').write_text(r.stdout);(out/'rustfmt-stderr.log').write_text(r.stderr);assert r.returncode==0,r.stderr
print('generated manifest',manifest);print('rustfmt syntax parse passed; Cargo build not started')

if '--metadata' in sys.argv:
 r=subprocess.run(['rustup','run','nightly-2026-07-20','cargo','metadata','--offline','--no-deps','--format-version','1','--manifest-path',str(manifest)],capture_output=True,text=True,timeout=30);(out/'metadata.json').write_text(r.stdout);(out/'metadata-stderr.log').write_text(r.stderr);assert r.returncode==0,r.stderr;data=json.loads(r.stdout);assert len(data['packages'])==1 and data['packages'][0]['name']=='jpeg-original-law-ticket';print('offline no-deps Cargo metadata passed; dependency graph and code not typechecked')
