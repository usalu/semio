"""🧪 Exercise actual same-action calculation projection replay."""
from pathlib import Path
p=Path(__file__).with_name("audit-xlsx-calculation-cursor.py");s=p.read_text();marker='with tempfile.TemporaryDirectory(dir=T/"🗑️generated") as d:'
assert s.count(marker)==1
for name in ("audit-xlsx-calculation-frame-injection.py","audit-xlsx-calculation-backing-injection.py","audit-xlsx-calculation-copies-injection.py","audit-xlsx-calculation-equality-injection.py","audit-xlsx-calculation-plan-injection.py","audit-xlsx-calculation-projections-injection.py"):
 s=s.replace(marker,Path(__file__).with_name(name).read_text()+"\n"+marker)
exec(compile(s,str(p),"exec"),{"__file__":str(p),"__name__":"__main__"})
print("actual calculation field projection receipt: exact zero-Work replay and foreign denial passed")
