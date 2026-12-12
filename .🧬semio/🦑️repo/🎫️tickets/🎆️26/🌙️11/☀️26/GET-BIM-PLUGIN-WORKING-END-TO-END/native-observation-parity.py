from pathlib import Path
import hashlib,json,re,sqlite3
p=Path(__file__).parent;fixture=json.loads((p/"ts-observation-generation-fixture.json").read_text());w=json.loads((p/"native-observation-generation-witness.json").read_text());patch=(p/"native-observation-generation.patch").read_text();assert hashlib.sha256(patch.encode()).hexdigest()==w["patchSha256"];lines=patch.splitlines(keepends=True);i=0;out={}
while i<len(lines):
 assert lines[i].startswith("--- a/");name=lines[i][6:].rstrip("\n");original=Path(name).read_text();assert hashlib.sha256(original.encode()).hexdigest()==w[name]["before"];old=original.splitlines(keepends=True);i+=2;new=[];pos=0
 while i<len(lines) and lines[i].startswith("@@ "):
  m=re.match(r"@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@",lines[i]);assert m;at=int(m.group(1))-1;new+=old[pos:at];pos=at;i+=1
  while i<len(lines) and not lines[i].startswith("--- ") and lines[i][:1] in (" ","+","-"):
   kind,value=lines[i][0],lines[i][1:]
   if kind in (" ","-"):assert old[pos]==value;pos+=1
   if kind in (" ","+"):new.append(value)
   i+=1
 new+=old[pos:];text="".join(new);assert hashlib.sha256(text.encode()).hexdigest()==w[name]["after"];out[name]=text
def one(suffix):return next(v for k,v in out.items() if k.endswith(suffix))
status=one("🎫️gate/📖️status/🦀️.rs");receipt=one("🎫️gate/📜️receipt/🦀️.rs");charge=one("📏️decision/💳️charge/🦀️.rs");rows=one("🎫️gate/📋️rows/🦀️.rs")
for expression in ('row["observationUncertain"]!=true','row["observedMegabytes"].as_u64().is_some()','at<=now && now-at<=integer(wait,"staleMilliseconds")','stats["observationId"]==row["observationId"]','tree["megabytes"]==row["observedMegabytes"]'):assert expression in status
assert receipt.index('transaction.replace(&self.anchor.root.join(&LAYOUT.grants)')<receipt.index('next["observationId"] = stats["observationId"].clone()')<receipt.index('transaction.revise_grant(&previous')
for s in ('observation.observed_megabytes.filter(|_| !overlapping)','next["observationUncertain"] = true.into()','fields.remove("observationId")','fields.remove("observationAtMs")'):assert s in receipt
assert charge.count('if grant.yes("observationUncertain"){return reserved(grant); }')==3
assert 'if grant.yes("observationUncertain"){return raw; }' in charge
assert 'remove_if_present(&directory.join(format!("{id}.stats")))?' in rows
con=sqlite3.connect(":memory:");query="select case when ?1 is not null and ?1=?2 and ?3<=?4 and ?4-?3<=?5 and ?6 is not null then ?6 else null end"
for x in fixture["cases"]:
 model=x["value"] if x["mainId"] is not None and x["mainId"]==x["statsId"] and x["at"]<=fixture["now"] and fixture["now"]-x["at"]<=fixture["maximumAge"] and x["value"] is not None else None
 sql=con.execute(query,(x["mainId"],x["statsId"],x["at"],fixture["now"],fixture["maximumAge"],x["value"])).fetchone()[0]
 assert model==sql==x["expected"],x
print(json.dumps({"patchSha256":w["patchSha256"],"preimagesVerified":len(out),"vectors":len(fixture["cases"]),"oracle":"sqlite", "rustExecuted":False}))
