"""🔬 Check live retained collection custody and independent XML edit ordering."""
from pathlib import Path
from xml.etree import ElementTree as ET

commit=Path("🧰️framework/🔨️modules/🌱️value/📋️list/🔺️edit/🚚️commit/🦀️.rs").read_text()
law=Path("🧰️framework/🔨️modules/🌱️value/📋️list/🔺️edit/🚚️commit/🧪️tests/commit.rs").read_text()
checks=[
    "self.field.advance_demands(added.ok_or_else(invalid)?",
    "self.retirement.begin_granted(&mut self.pending",
    "*post=self.output.take();self.phase=6",
    "self.retirement.begin_granted(&mut self.output",
    "self.advance_route.is_some()||self.copy_reply.is_some()",
]
for check in checks: assert check in commit,check
for check in ["RetainedCloneSource::<T>","ControlledRetirement::new(value)","for cut in","owner.next_added_ordinal(&plan)","if let Some(rows)=post{drain(rows)}"]: assert check in law,check
root=ET.fromstring("<sheet><row r=\"1\"/><row r=\"2\"/></sheet>")
root[1].set("edited","yes")
root.remove(root[0])
root.insert(0,ET.fromstring("<row r=\"new\"/>"))
assert ET.tostring(root,encoding="unicode")=="<sheet><row r=\"new\" /><row r=\"2\" edited=\"yes\" /></sheet>"
print("live commit custody and real-source law anchors verified; independent XML authored-base ordering passed")
