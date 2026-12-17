from pathlib import Path
import difflib
root=Path(__file__).resolve().parents[7]
ticket=Path(__file__).parent
name="🧰️framework/🔨️modules/🧵️job/⏱️context/⏸️park/🦀️.rs"
original=(root/name).read_text()
a="impl<R> OriginalOwnedCallerReturn<R>{\n";assert original.count(a)==1
candidate=original.replace(a,a+(ticket/"original-owned-funded-return-dec13.rs").read_text(),1)
patch="".join(difflib.unified_diff(original.splitlines(True),candidate.splitlines(True),fromfile="a/"+name,tofile="b/"+name))
(ticket/"original-owned-funded-return-dec13.guarded.patch").write_text(patch)
(ticket/"🗑️generated/original-owned-funded-return-parse.rs").write_text(candidate)
print("guarded original park source")
