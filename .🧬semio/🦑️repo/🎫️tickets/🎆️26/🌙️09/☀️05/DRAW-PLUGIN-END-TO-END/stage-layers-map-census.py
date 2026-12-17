from pathlib import Path
from difflib import unified_diff
root=Path("🧰️framework/🔨️modules/🖱️ui")
ticket=Path(__file__).parent
patch=[]
def edit(path, replacements):
 before=path.read_text();after=before
 for old,new in replacements:
  if after.count(old)!=1: raise ValueError(f"anchor {path}: {old[:100]!r}")
  after=after.replace(old,new,1)
 patch.extend(unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile=f"a/{path}",tofile=f"b/{path}"))
map_file=root/"🧬️contract/🌱️values/🗺️fixed-map-and-bytes/🦀️.rs"
edit(map_file,[("    pub fn len(&self) -> usize {\n        self.entries.len()\n    }","    /// 📏️ Returns payload and directory bytes currently owned by this map.\n    pub fn allocated_bytes(&self) -> usize {\n        self.entries.allocated_bytes()\n    }\n\n    pub fn len(&self) -> usize {\n        self.entries.len()\n    }")])
census=root/"🧠️runtime/🧱️primitives/📊️census/🦀️.rs"
before=census.read_text();old="self.backing::<(ui_contract::UiText, ui_contract::UiText)>(values.capacity())";new="self.owner(values.allocated_bytes())"
if before.count(old)!=2: raise ValueError("expected the two map census owners")
after=before.replace(old,new) + (ticket/"layers-map-census-native-test.rs").read_text()
patch.extend(unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile=f"a/{census}",tofile=f"b/{census}"))
(ticket/"layers-map-backing-candidate.patch").write_text("".join(patch))
