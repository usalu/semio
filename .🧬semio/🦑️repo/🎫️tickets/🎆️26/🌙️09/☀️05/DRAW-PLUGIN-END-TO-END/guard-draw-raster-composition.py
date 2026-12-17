from pathlib import Path
import hashlib,re,subprocess,sys

ticket=Path(__file__).parent
command=sys.argv[1]
assert command in ("check","parse","apply","typescript")
expected=sys.argv[2] if command=="apply" else None
compiler=sys.argv[2] if command=="parse" else None
names=sys.argv[3:] if expected or compiler else sys.argv[2:]
assert names
original={}
edited={}
def path_from(name):
 path=Path(name.strip())
 assert not path.is_absolute() and ".." not in path.parts and path.name!="AGENTS.md",path
 assert len(str(path).encode("utf-16-le"))//2<=256,path
 return path
def load(path):
 if path not in original:
  original[path]=path.read_bytes() if path.exists() else None
  edited[path]=original[path].decode("utf-8").replace("\r\n","\n") if original[path] is not None else None
 return edited[path]
def apply_hunk(path,lines,position,heading):
 expected="".join(line[1:] for line in lines if line.startswith((" ","-")))
 changed="".join(line[1:] for line in lines if line.startswith((" ","+")))
 source=load(path)
 assert source is not None,(name,path,"must exist")
 assert expected,(name,path,"empty update hunk")
 if position is not None and source.startswith(expected,position):
  index=position
 else:
  minimum=0
  if heading:
   minimum=source.index(heading)
  index=source.find(expected,minimum)
  assert index>=0 and source.find(expected,index+len(expected))<0,(name,path,"anchor",expected[:360])
 edited[path]=source[:index]+changed+source[index+len(expected):]
def consume_plain(text):
 path=None
 position=None
 offset=0
 hunk=[]
 lines=text.splitlines(keepends=True)
 def finish():
  nonlocal offset,hunk,position
  if position is not None:
   source=load(path)
   at=sum(len(line) for line in source.splitlines(keepends=True)[:position+offset])
   apply_hunk(path,hunk,at,None)
   offset+=sum(line.startswith("+")-line.startswith("-") for line in hunk)
   hunk=[];position=None
 for line in lines:
  if line.startswith("diff --git "):
   finish()
  elif line.startswith("--- a/"):
   finish();path=path_from(line[6:]);offset=0
  elif line=="--- /dev/null\n":
   finish();path=None;offset=0
  elif line.startswith("+++ b/"):
   seen=path_from(line[6:])
   if path is None:
    assert load(seen) is None,(name,seen,"already present")
    path=seen;edited[path]=""
   else:
    assert seen==path
  elif line.startswith("@@ "):
   finish()
   a=re.match(r"@@ -(\d+)(?:,(\d+))? \+",line)
   assert a,(name,path,line)
   position=max(int(a[1])-1,0)
   if int(a[1])==0:
    additions=[]
    at=lines.index(line)+1
    while at<len(lines) and lines[at].startswith("+") and not lines[at].startswith("+++ "):
     additions.append(lines[at][1:]);at+=1
    assert edited[path]=="" and additions,(name,path)
    edited[path]="".join(additions)
    position=None
  elif position is not None and line.startswith((" ","-","+")):
   hunk.append(line)
 finish()
def consume_custom(text):
 chunks=re.split(r"^\*\*\* (Update|Add|Delete) File: ([^\n]+)\n",text,flags=re.M)
 assert len(chunks)>1 and chunks[0].strip()=="*** Begin Patch",name
 for i in range(1,len(chunks),3):
  op,file,body=chunks[i:i+3]
  path=path_from(file)
  source=load(path)
  body=body.split("*** End Patch",1)[0].rstrip("\n")+"\n"
  if op=="Add":
   assert source is None,(name,path,"already present")
   assert all(line.startswith("+") for line in body.splitlines() if line),(name,path)
   edited[path]="".join(line[1:] for line in body.splitlines(keepends=True) if line.startswith("+"))
  elif op=="Update":
   parts=re.split(r"^@@([^\n]*)\n",body,flags=re.M)
   assert len(parts)>1 and not parts[0].strip(),(name,path)
   for at in range(1,len(parts),2):
    heading,hunk=parts[at:at+2]
    hunk=hunk.splitlines(keepends=True)
    assert all(line.startswith((" ","-","+","\n")) for line in hunk),(name,path)
    apply_hunk(path,hunk,None,heading.strip())
  else:
   raise ValueError((name,path,op))
for name in names:
 text=(ticket/name).read_text()
 if text.startswith("*** Begin Patch"):consume_custom(text)
 else:consume_plain(text)
 print(name,"anchored")
updated={}
digest=hashlib.sha256()
for path in sorted(edited):
 before=original[path]
 after=edited[path]
 assert after is not None
 newline="\r\n" if before is not None and b"\r\n" in before and before.count(b"\r\n")==before.count(b"\n") else "\n"
 current=after.replace("\n",newline).encode("utf-8")
 if before!=current:
  updated[path]=current
  digest.update(str(path).encode()+b"\x00"+hashlib.sha256(before or b"").digest()+hashlib.sha256(current).digest())
print(len(updated),"files",digest.hexdigest())
if command=="typescript":
 import json
 changes={str(path):data.decode("utf-8") for path,data in updated.items() if path.suffix in (".ts",".tsx",".json")}
 print("DRAW_STAGE_TYPESCRIPT="+json.dumps(changes,ensure_ascii=False))
if compiler:
 count=0
 for path,data in updated.items():
  if path.suffix==".rs":
   result=subprocess.run([compiler,"--edition=2024","-Zparse-crate-root-only","-"],input=data,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
   assert result.returncode==0,(path,result.stderr.decode())
   count+=1
 print("Parsed",count,"composed Rust files with the pinned compiler")
if command=="apply":
 assert expected==digest.hexdigest(),(expected,digest.hexdigest())
 for path in updated:
  assert (path.read_bytes() if path.exists() else None)==original[path],(path,"changed while composing")
 for path,data in updated.items():
  assert (path.read_bytes() if path.exists() else None)==original[path],(path,"changed before write")
  path.parent.mkdir(parents=True,exist_ok=True)
  path.write_bytes(data)
 for path,data in updated.items():
  assert path.read_bytes()==data,(path,"readback")
