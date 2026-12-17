from pathlib import Path
import json,re,sqlite3
p=Path(__file__).parent
law=json.loads((p/"checkpoint-page-membership-law.json").read_text())
schema=json.loads((p/"checkpoint-page-membership.schema.json").read_text())
assert schema["$defs"]["page"]["properties"]["ordinal"]["maximum"]==131071
source=(p/"checkpoint-page-membership.rs").read_text()
sql=re.findall(r'"((?:SELECT|INSERT INTO) [^"\\]+)"',source)
def query(prefix):
 matches=list(dict.fromkeys(s for s in sql if s.startswith(prefix)))
 assert len(matches)==1,(prefix,matches)
 return matches[0]
check=query("SELECT EXISTS(SELECT 1 FROM hub_artifact_cas_reservation")
sealed=query("SELECT EXISTS(SELECT 1 FROM hub_checkpoint_page_seal")
previous=query("SELECT digest FROM hub_checkpoint_page_fact")
next_page=query("SELECT COALESCE(MAX(ordinal)+1,0)")
insert_page=query("INSERT INTO hub_checkpoint_page_fact")
read_seal=query("SELECT pages FROM hub_checkpoint_page_seal")
insert_seal=query("INSERT INTO hub_checkpoint_page_seal")
membership=query("SELECT EXISTS(SELECT 1 FROM hub_artifact_cas_reference")
db=p/"🗑️generated/checkpoint-page-membership.sqlite"
db.unlink(missing_ok=True)
con=sqlite3.connect(db)
live=Path("🌎️hub/📇️directory/🪶️sqlite/🗃️table-schema/🦀️.rs").read_text()
for table in ("hub_artifact_cas_reservation","hub_artifact_cas_reference"):
 m=re.search(r"CREATE TABLE IF NOT EXISTS "+table+r" \(.*?\);",live,re.S)
 assert m,table
 con.executescript(m.group(0))
con.executescript((p/"checkpoint-page-membership.sql").read_text())
space,doc=law["space"],law["document"];cp=bytes.fromhex(law["checkpoint"]);epoch=law["epoch"];generation=law["generation"];expiry=law["expiry"];now=law["now"];plan=b"exact-plan";scope=(space,doc,cp,epoch)
con.execute("INSERT INTO hub_artifact_cas_reservation VALUES (?,?,?,?,?,?,?)",(space,doc,cp,generation,epoch,expiry,plan));con.commit()
def admitted(t=scope,g=generation,e=expiry,n=now,pl=plan):return con.execute(check,(t[0],t[1],t[2],g,t[3],e,n,pl)).fetchone()[0]==1
def stage(index,digest,t=scope):
 if not admitted(t):raise ValueError("reservation")
 was_sealed=con.execute(sealed,t).fetchone()[0]
 row=con.execute(previous,(*t,index)).fetchone()
 if row is not None:
  if row[0]!=digest:raise ValueError("changed")
  return
 if was_sealed:raise ValueError("sealed")
 if con.execute(next_page,t).fetchone()[0]!=index:raise ValueError("order")
 con.execute(insert_page,(*t,index,digest));con.commit()
def seal(count,t=scope):
 if not admitted(t):raise ValueError("reservation")
 if con.execute(next_page,t).fetchone()[0]!=count:raise ValueError("count")
 row=con.execute(read_seal,t).fetchone()
 if row is None:con.execute(insert_seal,(*t,count));con.commit()
 elif row[0]!=count:raise ValueError("changed")
def has(digest,s=space,d=doc,c=cp):return con.execute(membership,(s,d,c,digest)).fetchone()[0]==1
def refuses(f):
 try:f()
 except ValueError:return
 raise AssertionError("operation should refuse")
pages=[bytes.fromhex(x) for x in law["pages"]]
assert not admitted((space,"other",cp,epoch)) and not admitted((space,doc,bytes(32),epoch)) and not admitted(n=expiry) and not admitted(pl=b"changed")
assert not has(pages[0]);refuses(lambda:stage(1,pages[1]));stage(0,pages[0]);stage(0,pages[0]);refuses(lambda:stage(0,pages[1]));con.close();con=sqlite3.connect(db);assert admitted();stage(1,pages[1]);refuses(lambda:seal(1));seal(2);seal(2);refuses(lambda:stage(2,bytes(32)))
con.execute("INSERT INTO hub_artifact_cas_reference(space_id,document_id,checkpoint_id,generation,write_epoch,plan) VALUES (?,?,?,?,?,?)",(space,doc,cp,8,epoch,plan));con.commit();assert has(pages[0]) and has(pages[1]) and not has(bytes(32));assert not has(pages[0],d="other") and not has(pages[0],c=bytes(32));con.execute(insert_page,(*scope,2,bytes(32)));con.commit();assert not has(bytes(32));con.close()
con=sqlite3.connect(db);assert has(pages[0]);con.execute("DELETE FROM hub_artifact_cas_reference WHERE space_id=? AND document_id=? AND checkpoint_id=?",(space,doc,cp));con.commit();assert not has(pages[0]);con.execute("INSERT INTO hub_artifact_cas_reference(space_id,document_id,checkpoint_id,generation,write_epoch,plan) VALUES (?,?,?,?,?,?)",(space,doc,cp,9,epoch+1,plan));con.commit();assert not has(pages[0]);con.close()
print("SQLite reservation, immutable ordered facts, seal, scoped lookup, reopen and revocation passed")
