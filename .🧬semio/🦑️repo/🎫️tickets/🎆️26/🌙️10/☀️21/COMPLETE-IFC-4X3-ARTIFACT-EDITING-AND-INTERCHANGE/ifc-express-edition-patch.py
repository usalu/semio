from pathlib import Path
from difflib import unified_diff
import hashlib
source=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/⚖️validation/evaluator.ts")
expected="f760b0f213dc935f6f2366fb03924d8bd149c50fa665e1f188b86485df986b83"
raw=source.read_bytes()
if hashlib.sha256(raw).hexdigest()!=expected:raise ValueError("evaluator preimage changed")
old=raw.decode(); marker="export class ExpressEvaluator {"
if old.count(marker)!=1:raise ValueError("class anchor")
head,body=old.split(marker)
line="const enumerationNames=new Set(Object.values(ifc4x3Catalog.types).flatMap(type=>type.kind==='enum'?type.members:[]));\n"
if head.count(line)!=1:raise ValueError("enum anchor")
head=head.replace(line,line.replace("enumerationNames", "defaultEnumerationNames"))
body=body.replace("ifc4x3Catalog","this.catalog").replace("enumerationNames.has(name)","this.enumerationNames.has(name)")
body="\n readonly catalog:typeof ifc4x3Catalog; readonly enumerationNames:Set<string>;"+body
anchor="usedIn?:(entity:ExpressValue,role:string)=>Promise<ExpressValue>){this.program=program;"
replacement="usedIn?:(entity:ExpressValue,role:string)=>Promise<ExpressValue>,catalog:typeof ifc4x3Catalog=ifc4x3Catalog){this.catalog=catalog;this.enumerationNames=catalog===ifc4x3Catalog?defaultEnumerationNames:new Set(Object.values(catalog.types).flatMap(type=>type.kind==='enum'?type.members:[]));this.program=program;"
if body.count(anchor)!=1:raise ValueError("constructor anchor")
body=body.replace(anchor,replacement)
new=head+marker+body
patch=''.join(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(source),tofile='b/'+str(source)))
(Path(__file__).parent/'ifc-express-edition.patch').write_text(patch)
