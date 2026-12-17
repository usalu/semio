from pathlib import Path
import re
ticket=Path(__file__).parent
base=(ticket/"image-original-complete.guarded.patch").read_text()
owner=(ticket/"draw-original-jpeg-candidate.rs").read_text()
candidate=(ticket/"🗑️generated"/"jpeg-paged"/"owner-direct.rs").read_text()
pattern=r"(?m)^--- /dev/null\n\+\+\+ b/[^\n]*🎞️original-jpeg\.rs\n@@ -0,0 \+1,\d+ @@\n(?:\+[^\n]*\n)*"
matches=list(re.finditer(pattern,base))
assert len(matches)==1
match=matches[0]
section=match.group()
header=section.splitlines(keepends=True)[:2]
added="".join(line[1:] for line in section.splitlines(keepends=True)[3:])
assert added==owner,"guarded JPEG source differs from staged exact anchor"
lines=candidate.splitlines(keepends=True)
replacement="".join(header)+f"@@ -0,0 +1,{len(lines)} @@\n"+"".join("+"+line for line in lines)
result=base[:match.start()]+replacement+base[match.end():]
assert result.count("\n+++ b/")==19
(ticket/"image-original-jpeg-paged.guarded.patch").write_text(result)
print("guarded 19-file JPEG source anchor matches; independent decoder overlays still required")
