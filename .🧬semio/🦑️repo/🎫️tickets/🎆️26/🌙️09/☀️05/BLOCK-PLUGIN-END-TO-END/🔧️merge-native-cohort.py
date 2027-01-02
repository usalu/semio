from pathlib import Path
import difflib,re,sys
ticket=Path(__file__).parent
order=["🩹️picker-fixed-text-builder.patch","🩹️picker-fixed-text-tests.patch","🩹️picker-fixed-text-consumer.patch","🩹️picker-wire-carrier.patch","🩹️picker-native-validation.patch","🩹️picker-published-opt-in.patch","🩹️picker-opt-in-law.patch","🩹️picker-poll-hold.patch","🩹️picker-poll-hold-tests.patch","🩹️picker-poll-fields.patch","🩹️picker-poll-fields-tests.patch","🩹️picker-poll-wit-preparation.patch","🩹️picker-poll-wit-preparation-tests.patch","🩹️picker-native-envelope-overlay.patch","🩹️picker-host-refusal-test.patch","🩹️picker-native-owned-output-test.patch","🩹️picker-turn-token.patch","🩹️picker-turn-token-tests.patch","🩹️picker-resident-ack.patch","🩹️picker-resident-ack-tests.patch"]
virtual={}; baseline={}; applied=[]
def locate(hay,needle):
 return [i for i in range(len(hay)-len(needle)+1) if hay[i:i+len(needle)]==needle]
for name in order:
 lines=(ticket/name).read_text().splitlines(keepends=True);i=0
 while i<len(lines):
  if not lines[i].startswith("--- "):i+=1;continue
  oldpath=lines[i][4:].rstrip("\n");newpath=lines[i+1][6:].rstrip("\n");i+=2
  if oldpath=="/dev/null":
   if newpath in virtual or Path(newpath).exists():raise RuntimeError(f"{name}: duplicate new path {newpath}")
   source=[]
  else:
   if not Path(oldpath[2:]).exists() and oldpath[2:] not in virtual:raise RuntimeError(f"{name}: missing preimage {oldpath}")
   source=virtual.get(oldpath[2:],Path(oldpath[2:]).read_text() if Path(oldpath[2:]).exists() else "").splitlines(keepends=True)
  if newpath not in baseline: baseline[newpath]="" if oldpath=="/dev/null" else Path(oldpath[2:]).read_text()
  while i<len(lines) and not lines[i].startswith("--- "):
   if not lines[i].startswith("@@ "):i+=1;continue
   header=lines[i].rstrip();i+=1;before=[];after=[];added=[]
   while i<len(lines) and not lines[i].startswith(("@@ ","--- ")):
    row=lines[i];i+=1
    if row.startswith((" ","-")):before.append(row[1:])
    if row.startswith((" ","+")):after.append(row[1:])
    if row.startswith("+"):added.append(row[1:])
   found=locate(source,before) if before else ([0] if not source else [])
   if len(found)==1:
    at=found[0];source[at:at+len(before)]=after
   elif len(found)==0 and name=="🩹️picker-poll-hold.patch" and newpath.endswith("/📥️original-media/🦀️.rs"):
    marker=['#[path = "🧭️runtime.rs"]\n']; found=locate(source,marker)
    if len(found)!=1 or added!=['#[path = "picker-poll-hold.rs"]\n','pub(crate) mod picker_poll_hold;\n']:raise RuntimeError(f"{name}: shared module insertion is ambiguous")
    source[found[0]:found[0]]=added
    applied.append(f"{name}: resolved shared runtime module insertion against unique marker")
   else:raise RuntimeError(f"{name}: preimage has {len(found)} matches in {newpath}: {header}")
  virtual[newpath]="".join(source)
  applied.append(f"{name}: {newpath}")
result=[]
for path,new in virtual.items():
 old=baseline[path]
 if old==new:continue
 result.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="/dev/null" if not old and not Path(path).exists() else "a/"+path,tofile="b/"+path))
(ticket/"🩹️picker-native-cohort-merged.patch").write_text("".join(result))
(ticket/"📝️picker-native-cohort-merge.md").write_text("# Native picker staged merge\n\n"+"\n".join("- "+line for line in applied)+f"\n\n{len(virtual)} source/fixture paths; {len(order)} input patches. All unchanged preimages required an exact unique match; the shared module insertion was separately anchored. Source files were not written.\n")
print(f"merged {len(order)} patches into {len(virtual)} virtual paths")
