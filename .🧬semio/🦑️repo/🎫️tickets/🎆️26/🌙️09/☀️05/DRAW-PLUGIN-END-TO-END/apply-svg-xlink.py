import pathlib,sys
patch=pathlib.Path(__file__).with_name("svg-xlink-writer.guarded.patch").read_text().splitlines(keepends=True)
changes=[]
i=0
while i<len(patch):
 if not patch[i].startswith("--- a/"): i+=1; continue
 path=pathlib.Path(patch[i][6:].rstrip("\n")); i+=2
 old=path.read_text().splitlines(keepends=True); new=[]; cursor=0
 while i<len(patch) and not patch[i].startswith("--- a/"):
  if not patch[i].startswith("@@ "): i+=1; continue
  import re
  m=re.match(r"@@ -(\d+)(?:,\d+)? \+(\d+)",patch[i]); assert m
  at=int(m.group(1))-1; assert at>=cursor; new.extend(old[cursor:at]); cursor=at; i+=1
  while i<len(patch) and not patch[i].startswith("--- a/") and patch[i][:1] in (" ","-","+"):
   line=patch[i]; sign=line[0]; body=line[1:]
   if sign in (" ","-"):
    if cursor>=len(old) or old[cursor]!=body: raise SystemExit(f"stale source: {path}:{cursor+1}")
    cursor+=1
   if sign in (" ","+"): new.append(body)
   i+=1
 new.extend(old[cursor:]); changes.append((path,"".join(new)))
if len(changes)!=4: raise SystemExit(f"expected four files, got {len(changes)}")
if "--apply" in sys.argv:
 for path,data in changes: path.write_text(data)
 print("applied",len(changes),"guarded files")
else: print("guard passed",len(changes),"files")
