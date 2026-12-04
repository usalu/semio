"""🧪 Compare portable XML equality cases with independent Expat node events."""
from pathlib import Path
from xml.parsers import expat
import json
fixture=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🧪️tests/🔬️retained-equality/cases.json")

def parse(text):
    parser=expat.ParserCreate();parser.ordered_attributes=True
    roots=[];stack=[];cdata=False
    def start(name, attrs):
        node=["element",name,list(zip(attrs[::2],attrs[1::2])),[]]
        (stack[-1][3] if stack else roots).append(node);stack.append(node)
    def end(name): assert stack.pop()[1]==name
    def chars(value):
        if not value:return
        children=stack[-1][3];kind="cdata" if cdata else "text"
        if children and children[-1][0]==kind:children[-1][1]+=value
        else:children.append([kind,value])
    def instruction(target, data):stack[-1][3].append(["processing",target,data])
    def begin_cdata():
        nonlocal cdata
        cdata=True
    def end_cdata():
        nonlocal cdata
        cdata=False
    parser.StartElementHandler=start;parser.EndElementHandler=end;parser.CharacterDataHandler=chars;parser.ProcessingInstructionHandler=instruction;parser.StartCdataSectionHandler=begin_cdata;parser.EndCdataSectionHandler=end_cdata
    parser.Parse(text,True);assert len(roots)==1;return roots[0]

cases=json.loads(fixture.read_text())
for row in cases:assert (parse(row["left"])==parse(row["right"]))==row["equal"],row["id"]
print(f"Expat {expat.EXPAT_VERSION}: {len(cases)} structural XML equality cases passed")
