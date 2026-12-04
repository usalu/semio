"""🧪 Exercise actual fixed-capacity calculation semantic frame."""
from pathlib import Path
p=Path(__file__).with_name("audit-xlsx-calculation-cursor.py")
s=p.read_text(); marker='with tempfile.TemporaryDirectory(dir=T/"🗑️generated") as d:'
assert s.count(marker)==1
s=s.replace(marker,Path(__file__).with_name("audit-xlsx-calculation-frame-injection.py").read_text()+"\n"+marker)
exec(compile(s,str(p),"exec"),{"__file__":str(p),"__name__":"__main__"})
print("actual calculation semantic frame: all decisions, original inverse and bounded ownership passed")
