"""🧪 Exercise actual native calculation field-copy routing and close."""
from pathlib import Path
p=Path(__file__).with_name("audit-xlsx-calculation-cursor.py");s=p.read_text();marker='with tempfile.TemporaryDirectory(dir=T/"🗑️generated") as d:'
assert s.count(marker)==1
for name in ("audit-xlsx-calculation-frame-injection.py","audit-xlsx-calculation-backing-injection.py","audit-xlsx-calculation-copies-injection.py"):
 s=s.replace(marker,Path(__file__).with_name(name).read_text()+"\n"+marker)
exec(compile(s,str(p),"exec"),{"__file__":str(p),"__name__":"__main__"})
print("actual calculation copies: branch selection, pending recovery and ordered close passed")
