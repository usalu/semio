from pathlib import Path
from difflib import unified_diff
import json
T=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️surface/🪟️compound-vertices/🧳️native/🧪️tests")
p=base/"🦀️.rs"; old=p.read_text(); new=old+"\n#[path = \"🚪️.rs\"]\nmod door_law;\n"; parts=list(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p)))
for name,content in [("🚪️.rs",(T/"door-native-differential.rs").read_text()),("🚪️.json",json.dumps(json.loads((T/"door-mixed-proof-cases.json").read_text()),separators=(",",":"))+"\n")]:
 path=base/name; parts.extend(unified_diff([],content.splitlines(keepends=True),fromfile="/dev/null",tofile="b/"+str(path)))
(T/"door-native-differential-draft.patch").write_text("".join(parts))
