"""🧪 Compile the production request cursor against the neutral invocation corpus."""
import json
import shutil
import subprocess
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
request = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📤️publication/📡️invocation/🧾️request-work"
text = (request / "🦀️.rs").read_text()
cursor = text[text.index("pub trait FlowInvocationRequestSource"):text.index("#[derive(semio_framework_value::RetireOwned)]")]
text = (root / "🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🔤️text/🦀️.rs").read_text()
escape = text[text.index("pub fn canonical_escaped_byte"):text.index("use semio_framework_value::{RetirementDemand")]
fixture = json.loads((request / "🧪️laws/📁️cases.json").read_text())
sources = ["mod semio_framework_pack_json {" + escape + "}", cursor]
keys = {"neuron_id":"neuronId", "operator_id":"operatorId", "input_json":"inputJson", "dependency_json":"dependencyJson", "operator_version":"operatorVersion", "window_id":"windowId", "window_kind_id":"windowKindId", "extension_id":"extensionId"}
for i, row in enumerate(fixture):
    row["extensionId"] = "extension"
    sources += [f"struct Case{i}; impl FlowInvocationRequestSource for Case{i} {{", "fn invocation_source_identity(&self)->usize{0}", f'fn node_hash(&self)->u64{{{row["nodeHash"]}}}']
    for fn, key in keys.items():
        data = ",".join(map(str,row[key].encode()))
        sources += [f'fn {fn}(&self)->&str{{std::str::from_utf8(&[{data}]).unwrap()}}']
    sources += ["}"]
sources += ["fn main() {"]
for i,row in enumerate(fixture):
    resume = str(row["resume"]).lower()
    sources += [f"{{let mut cursor=RequestCursor::default();let mut out=Vec::new();while let Some((chunk,n))=cursor.chunk(&Case{i},{resume}){{out.extend_from_slice(&chunk[..n]);}} println!(\"{{}}\",String::from_utf8(out).unwrap());}}"]
sources += ["}"]
out = ticket / "🗑️generated" / "retry-wire-check"
subprocess.run([shutil.which("rustc"),"--edition=2024","-","-o",str(out)],input="\n".join(sources),text=True,check=True)
rows = subprocess.check_output([out],text=True).splitlines()
assert rows == [row["expected"] for row in fixture]
assert [json.loads(row).get("roundUnits") for row in rows] == [4096,4096]
print("Passed initial and resumed invocation bytes, including Unicode, escapes and maximum node hash")
