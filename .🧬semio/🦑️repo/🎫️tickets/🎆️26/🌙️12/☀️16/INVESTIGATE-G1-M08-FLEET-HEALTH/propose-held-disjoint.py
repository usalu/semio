from pathlib import Path
import difflib,hashlib,json,tomllib
root=Path.cwd();ticket=Path(__file__).parent;opened={}
for row in map(json.loads,(root/".cache/f/conflicts/events.jsonl").read_text().splitlines()):
 path=row.get("path")
 if row.get("event")=="conflict-detected":opened[path]=row
 elif row.get("event")=="conflict-resolved" and path in opened and opened[path].get("hlc")==row.get("hlc"):opened.pop(path)
patch=[];merged=[];blocked=[]
for path,row in opened.items():
 if not row.get("held"):continue
 try:
  local=(root/path).read_bytes();incoming=(root/".cache/f/preserved-held"/row["sha256"]/"payload").read_bytes();base=(root/".cache/f/preserved-held"/(row.get("base") or "missing")/"payload").read_bytes()
  if hashlib.sha256(local).hexdigest()!=row.get("local") or hashlib.sha256(incoming).hexdigest()!=row["sha256"] or hashlib.sha256(base).hexdigest()!=row.get("base"):raise ValueError("content changed or digest mismatch")
  b=base.decode().splitlines(True);l=local.decode().splitlines(True);r=incoming.decode().splitlines(True)
  def edits(target):return [(i,j,tuple(target[k:z])) for tag,i,j,k,z in difflib.SequenceMatcher(None,b,target,autojunk=False).get_opcodes() if tag!="equal"]
  le=edits(l);re=edits(r);combined=list(le)
  for change in re:
   if change in combined:continue
   i,j,_=change
   if any(max(i,a)<=min(j,c) for a,c,_ in combined):raise ValueError("overlap")
   combined.append(change)
  answer=b[:]
  for i,j,text in sorted(combined,key=lambda x:(x[0],x[1]),reverse=True):answer[i:j]=text
  candidate="".join(answer)
  if path.endswith(".json"):json.loads(candidate)
  if path.endswith(".toml"):tomllib.loads(candidate)
  patch.extend(difflib.unified_diff(local.decode().splitlines(True),answer,fromfile=path,tofile=path,n=2));merged.append((path,hashlib.sha256(candidate.encode()).hexdigest()))
 except (OSError,ValueError,UnicodeError,KeyError) as error:blocked.append((path,str(error)))
(ticket/"🗑️generated"/"held-disjoint-proposals.patch").write_text("".join(patch))
(ticket/"held-disjoint-proposals.md").write_text("# Held Disjoint Proposals\n\nRead-only candidates for exact duplicate or conservatively disjoint line edits against a verified base. JSON and TOML candidates are parsed; other languages, semantics, current server heads and publication have not been verified. No changes were applied and no conflicts were resolved.\n\n"+"".join("- `"+p+"`: candidate `"+d+"`\n" for p,d in merged)+"\nBlocked: "+repr(blocked)+"\n")
print("candidates",len(merged),"blocked",len(blocked))
