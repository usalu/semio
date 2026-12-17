from collections import Counter
from pathlib import Path
import re

ticket = Path(__file__).parent
fixture = Path("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🎬️demo/🗣️.dsl.semio")
original = (ticket / "🗑️generated/native-identity-probe/original.dsl.semio").read_text()
transform = "transform { x=0 y=0 a=1 b=0 c=0 d=1 }"
block = "transform {\n  x=0 y=0 a=1 b=0 c=0 d=1\n}\n"
text = original.replace("{ordinal=", "{ ordinal=").replace("{key=", "{ key=")
text = text.replace(transform + " width=512 height=512 image=semio-emblem parameters=[]}", "width=512 height=512 image=semio-emblem\n" + block + "parameters=[ ] }")
text = text.replace(transform + " adjustment=brightnessContrast parameters=[]}", "adjustment=brightnessContrast\n" + block + "parameters=[ ] }")
text = text.replace("subset=image}", "subset=image }").replace("values=[] items=[] members=[]", "values=[ ] items=[ ] members=[ ]")
lex = lambda s: re.findall(r"\"[^\"]*\"|[^\s{}\[\]]+", s)
assert Counter(lex(text)) == Counter(lex(original))
records = lambda s: re.findall(r"\{ ?ordinal=.*?parameters=\[ *\] ?\}", s, re.S)
assert len(records(original)) == len(records(text)) == 2
for before, after in zip(records(original), records(text)):
    assert Counter(lex(before)) == Counter(lex(after))
    assert block.rstrip() in after
assert len(text.encode()) == 687
assert fixture.read_text() == text
out = ticket / "🗑️generated/native-identity-probe/predicted.dsl.semio"
out.write_text(text)
print("687 bytes; independent lexical fields preserved")
