"""🧩 Stage one exact effect-backed PagedList append without editing product files."""
from pathlib import Path
source_path=Path("🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs")
source=source_path.read_text()
method=Path(__file__).with_name("xlsx-paged-effect-append-stage.rs").read_text()
anchor="    pub fn push_reserved(&mut self, value: T) -> Result<(), T> {"
assert source.count(anchor)==1 and "pub fn push_reserved_effect(" not in source
source=source.replace(anchor,"".join("    "+line if line.strip() else line for line in method.splitlines(keepends=True))+"\n"+anchor,1)
print("unique PagedList effect append anchor verified")
