from pathlib import Path
import hashlib,os,re,subprocess
w=next(t for t in Path(".🧬semio").glob("**/GET-CAD-WORKING-END-TO-END") if (t/"verify-history-retirement.py").exists())
plugin=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
physical=Path("🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🦀️.rs")
logic=plugin/"🧵️instance/🧾️typed-operations/📥️staging/📬️publication/👶️child-operation-unit/🦀️.rs"
ownership=plugin/"🏛️ownership/🦀️.rs"
files={p:p.read_bytes() for p in (physical,logic,ownership)}
def extract(path,pattern):
 m=re.search(pattern,files[path].decode(),re.MULTILINE|re.DOTALL)
 assert m,pattern
 return m.group(0)
blocks=["use std::mem::size_of;\n#[derive(Debug)] struct ValueError;\nfn original_failure(_: &'static str)->ValueError{ValueError}"]
for name in ("RetainedCloneGrant","RetainedCloneProgress","RetirementDemand"):
 blocks.append("#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\n"+extract(physical,rf"^pub struct {name} \{{.*?^\}}"))
for name in ("plugin_grant_funds","plugin_grant_shortfall"):
 blocks.append(extract(ownership,rf"^pub fn {name}\(.*?^\}}"))
blocks.extend([
 extract(logic,r"^fn original_header<T>\(\).*?$"),
 extract(logic,r"^fn release_empty_recipient<T>\(.*?^\}"),
 extract(logic,r"^#\[cfg\(test\)\]\nmod recipient_tests\{.*?^\}"),
])
g=w/"🗑️generated/flow-empty-recipient-source"
g.mkdir(exist_ok=True)
source=g/"probe.rs"
source.write_text("\n".join(blocks),encoding="utf-8")
suffix=".exe" if os.name=="nt" else ""
tool,=sorted((Path.home()/".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc"+suffix))
target=g/("probe"+suffix)
log=g/"native.log"
with log.open("w") as evidence:
 subprocess.run([str(tool),"--edition=2024","--test",str(source),"-o",str(target)],stdout=evidence,stderr=subprocess.STDOUT,check=True)
 subprocess.run([str(target),"--test-threads=1"],stdout=evidence,stderr=subprocess.STDOUT,check=True)
 for file,content in files.items():
  assert file.read_bytes()==content
  print(hashlib.sha256(content).hexdigest(),file,file=evidence)
print(log.read_text())
