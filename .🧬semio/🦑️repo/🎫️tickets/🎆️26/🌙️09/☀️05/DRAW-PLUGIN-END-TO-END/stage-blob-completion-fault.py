from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
path=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/blob-page-effect.ts")
old=path.read_text();new=old
a='import { encodePackValue } from "@semio-tech/framework/packs";'
b='import { encodeFaultPack } from "@semio-tech/framework/packs";'
assert new.count(a)==1;new=new.replace(a,b)
a="Array.from(encodePackValue(fault))";b="Array.from(encodeFaultPack(fault))"
assert new.count(a)==1;new=new.replace(a,b)
held=Path("/Users/ueli/.lv/o/3f08/c/119fdbd10e38")/path
assert held.read_text()==old,"held component source diverged"
patch="".join(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
(ticket/"blob-completion-fault-pack.DRAFT.patch").write_text(patch)
out=ticket/"🗑️generated/blob-completion-fault";out.mkdir(parents=True,exist_ok=True)
def relative(m):
 spec=m.group(1)
 if spec.startswith("."):
  return 'from '+repr(str((path.parent/spec).resolve()))
 return m.group(0)
pattern=r'from\s+["\']([^"\']+)["\']'
(out/"baseline.ts").write_text(re.sub(pattern,relative,old))
(out/"source.ts").write_text(re.sub(pattern,relative,new))
print("Staged exact held/live host fault encoder and generated isolated test source.")
