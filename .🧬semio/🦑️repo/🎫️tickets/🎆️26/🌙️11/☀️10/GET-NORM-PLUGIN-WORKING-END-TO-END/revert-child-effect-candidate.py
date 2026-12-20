from pathlib import Path
p=Path(__file__).parent / "child-effect-encapsulation-narrow.patch"
lines=p.read_text().splitlines(keepends=True)
changes=[]
i=0
while i<len(lines):
 if not lines[i].startswith("--- a/"): i+=1; continue
 path=Path(lines[i][6:].rstrip("\n")); i+=2
 original=path.read_text(); current=original
 while i<len(lines) and not lines[i].startswith("--- a/"):
  if not lines[i].startswith("@@"): i+=1; continue
  i+=1; before=[]; after=[]
  while i<len(lines) and not lines[i].startswith(("@@","--- a/")):
   line=lines[i]; i+=1
   if line.startswith((" ","-")): before.append(line[1:])
   if line.startswith((" ","+")): after.append(line[1:])
  a="".join(after); b="".join(before)
  if current.count(a)!=1: raise RuntimeError(f"source drift in {path}: {current.count(a)}")
  current=current.replace(a,b,1)
 changes.append((path,original,current))
if not all(path.read_text()==old for path,old,new in changes): raise RuntimeError("source changed")
for path,old,new in changes: path.write_text(new); print(path)
