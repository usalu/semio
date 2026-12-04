"""🧪 Exercise actual paid calculation refusal construction and cancellation."""
from pathlib import Path
from xml.etree import ElementTree as ET
p=Path(__file__).with_name("audit-xlsx-calculation-cursor.py");s=p.read_text();marker='with tempfile.TemporaryDirectory(dir=T/"🗑️generated") as d:'
assert s.count(marker)==1
for name in ("audit-xlsx-calculation-frame-injection.py","audit-xlsx-calculation-backing-injection.py","audit-xlsx-calculation-refusal-injection.py"):
 s=s.replace(marker,Path(__file__).with_name(name).read_text()+"\n"+marker)
try: ET.fromstring("<表:计算/>")
except ET.ParseError: pass
else: raise AssertionError("independent XML parser accepted an unbound prefix")
exec(compile(s,str(p),"exec"),{"__file__":str(p),"__name__":"__main__"})
print("actual calculation refusal: exact diagnostic, target and bounded cancellation passed")
