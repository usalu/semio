import hashlib,json,re,sys
from pathlib import Path
root=Path(sys.argv[1]);ticket=Path(__file__).parent;fixture=json.loads((ticket/"native-bim-codec-fixture.json").read_text());patch=(ticket/"native-bim-codec-parity.patch").read_text();assert hashlib.sha256(patch.encode()).hexdigest()==fixture["patchSha256"]
lines=patch.splitlines(keepends=True);i=0;outputs={}
while i<len(lines):
 assert lines[i].startswith("--- a/") and lines[i+1].startswith("+++ b/"); path=lines[i][6:].rstrip("\n");assert lines[i+1][6:].rstrip("\n")==path
 before=(root/path).read_text().splitlines(keepends=True);i+=2;out=[];offset=0
 while i<len(lines) and lines[i].startswith("@@ "):
  m=re.match(r"@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@",lines[i]);assert m;start=int(m.group(1))-1;out+=before[offset:start];offset=start;i+=1
  while i<len(lines) and not lines[i].startswith("--- ") and lines[i][:1] in (" ","+","-"):
   kind,content=lines[i][0],lines[i][1:]
   if kind in (" ","-"):assert before[offset]==content;offset+=1
   if kind in (" ","+"):out.append(content)
   i+=1
 out+=before[offset:];outputs[path]="".join(out)
assert len(outputs)==3
for case in fixture["cases"]:
 before=(root/case["path"]).read_text();after=outputs[case["path"]];pattern=r"((?:#\[[^\n]*\]\n)+)pub (?:struct|enum) "+re.escape(case["type"])+r"\b";old=re.search(pattern,before);new=re.search(pattern,after);assert old and new
 def attrs(match,kind):
  found=re.search(r"#\["+kind+r"\(([^\n]*)\)\]",match.group(1));return found.group(1) if found else ""
 oldvalue=attrs(old,"value");newvalue=attrs(new,"value");serde=attrs(new,"serde");assert case["added"] in serde and case["added"] not in oldvalue and case["added"] in newvalue
 if "camelCase" in serde:assert 'rename_all="camelCase"' in newvalue
assert len(fixture["cases"])==12
print(json.dumps({"files":len(outputs),"mismatchesFixed":len(fixture["cases"]),"patchSha256":fixture["patchSha256"]},sort_keys=True))
