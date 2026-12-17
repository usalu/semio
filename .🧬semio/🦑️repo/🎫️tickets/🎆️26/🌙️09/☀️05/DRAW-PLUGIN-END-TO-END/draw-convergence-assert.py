from pathlib import Path
import difflib,hashlib,json,zipfile
p=Path(__file__).parent
with zipfile.ZipFile(p/"🗑️generated/fleet-browser-head-differences-dec11.zip") as z:
 rows=[r for r in json.loads(z.read("manifest.json"))["items"] if r["state"]=="compare-both-changes" and r["path"].startswith("✏️s/")]
 assert len(rows)==4
 for index,row in enumerate(rows):
  blocks=[]
  for key in ("headSha256","peerSha256","heldSha256"):
   data=z.read(row[key]);assert hashlib.sha256(data).hexdigest()==row[key];blocks.append(data.decode().splitlines())
  base,peer,held=blocks
  changed=[];removed=[]
  for tag,i,j,k,l in difflib.SequenceMatcher(None,base,peer,autojunk=False).get_opcodes():
   if tag!="equal":changed.extend(peer[k:l])
   if tag in ("replace","delete"):removed.extend(line for line in base[i:j] if line.strip())
  assert not any(line in held for line in removed),row["path"]
  absent=[line for line in changed if line not in held]
  if index<3:assert not absent,(row["path"],len(absent))
  else:
   terms=(" fn new(identity:"," fn transfer("," fn cleanup_pending("," fn empty(","let delta=if state.projection"," fn step(&mut self,_original","*r.shells[slot].borrow_mut()=Some(State::new")
   assert len(absent)==len(terms)
   for term in terms:
    old=[line for line in absent if term in line];new=[line for line in held if term in line]
    assert len(old)==len(new)==1,term
    stream=iter(new[0]);assert all(any(c==d for d in stream) for c in old[0]),term
  print(index,"peer changed lines",len(changed),"nonidentical in held",len(absent))
