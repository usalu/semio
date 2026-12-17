from pathlib import Path
import subprocess,hashlib
t=Path(__file__).parent.resolve()
fe=Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema")
qualified=fe/"🗣️vocabulary/🏷️qualified-names/🦀️.rs"
owner=fe/"💡️inferences/🧭️cell-address/🦀️.rs"
out=t/"🗑️generated/shared-rich"
candidate=(out/"candidate.rs").read_text()
cut=candidate.index("/// 🚦️ Reports lookup or recursive hashing")
snippet=(t/"shared-rich-handoff.rs").read_text()
(out/"candidate-test.rs").write_text(candidate[:cut]+snippet)
s=owner.read_text()
a=s.rindex("#[derive",0,s.index("pub struct WorkbookSheetsCursor"))
b=s.index("/// 📄️ Resumable selection of the sheetData",a)
actual=s[a:b]
h=(t/"shared-rich-harness.rs").read_text().replace("__QUALIFIED__",str(qualified)).replace("__RICH__",str(t/"rich-string-cursor.rs")).replace("__SHEETS__",actual)
(out/"fixture.rs").write_text(h)
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
subprocess.run([str(out/"fixture")],check=True)
print("actual sheets SHA256",hashlib.sha256(actual.encode()).hexdigest())

import xml.etree.ElementTree as ET
r=ET.fromstring('<sst xmlns=\"urn:s\"><si xmlns=\"urn:x\"><t/></si><si><t/><r><t/></r></si><si><t/></si></sst>')
selected=[x for x in r if x.tag=='{urn:s}si']
assert len(selected)==2 and len(selected[0])==2 and len(selected[1])==1
print('ElementTree same-namespace ordinals passed')
