from difflib import unified_diff
from hashlib import sha256
from pathlib import Path
import re

ticket=Path(__file__).parent.resolve()
repo=Path.cwd()
relative=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs")
source=(repo/relative).read_bytes()
old=source.decode()
new=old

def replace(before, after):
    global new
    assert new.count(before)==1, before
    new=new.replace(before,after,1)

replace('A binary identical to the installed one changes nothing.', 'A byte-identical binary retains the installed inode and must still prove readiness before the gate is written.')
replace('healthy:gate?.ok===true&&gate.sha256===launched,','healthy:nativeGateQualifiedV1(gate,launched),')
replace('return installed!==undefined&&installed!==launched&&gate?.ok===true&&gate.sha256===installed;',
        'return installed!==undefined&&installed!==launched&&nativeGateQualifiedV1(gate,installed);')
replace('const gateFileV1=entry=>join(entry,"native","gate.json");',
        'const gateFileV1=entry=>join(entry,"native","gate.json");\nconst nativeReadinessPolicyV1=1;\nconst nativeGateQualifiedV1=(gate,digest)=>hex64V1(digest)&&gate?.version===1&&gate.ok===true&&gate.sha256===digest&&gate.nativeReadinessPolicy===nativeReadinessPolicyV1;')
replace('candidates=gate?.ok===true&&gate.sha256===fileShaV1(own)?[own]:[];',
        'candidates=nativeGateQualifiedV1(gate,fileShaV1(own))?[own]:[];')
replace('   if(code===0&&record?.ok===true)finish(undefined,typeof record.digest==="string"&&/^[a-f0-9]{64}$/u.test(record.digest)?record.digest:null);\n   else finish(',
        '   if(code===0&&record?.ok===true){\n    if(record.version!==1||record.nativeReadinessPolicy!==nativeReadinessPolicyV1)return finish("self-check lacks native readiness policy evidence");\n    return finish(undefined,hex64V1(record.digest)?record.digest:null);\n   }\n   finish(')
replace('JSON.stringify({version:1,...value,atMs:Date.now()})',
        'JSON.stringify({version:1,...value,...value.ok?{nativeReadinessPolicy:nativeReadinessPolicyV1}:{},atMs:Date.now()})')
replace(''' if(fileShaV1(target)===digest){
  const gate=readJson(gateFileV1(entry));
  if(gate?.ok!==true||gate.sha256!==digest)writeGateV1(entry,{ok:true,sha256:digest,reason:""});
  let held;try{held=readFileSync(digestFile,"utf8").trim();}catch{held=undefined;}
  if(held===undefined||!/^[a-f0-9]{64}$/u.test(held))writeAtomic(digestFile,expect?.sourceDigest??digest);
  return {action:"current",digest,sourceDigest:hex64V1(held)&&held!==digest?held:expect?.sourceDigest??null};
 }''',
''' const identical=fileShaV1(target)===digest;
 if(identical&&nativeGateQualifiedV1(readJson(gateFileV1(entry)),digest)){
  let held;try{held=readFileSync(digestFile,"utf8").trim();}catch{}
  if(hex64V1(held)&&held!==digest&&(expect?.sourceDigest==null||held===expect.sourceDigest))return {action:"current",digest,sourceDigest:held};
 }''')
replace(''' if(expect?.sourceDigest!=null&&reported!==null&&reported!==expect.sourceDigest){rmSync(fresh,{force:true});const reason=\x60the binary was built from \x24{reported.slice(0,12)} and not from \x24{expect.sourceDigest.slice(0,12)} of its record\x60;''',
''' if(expect?.sourceDigest!=null&&reported!==expect.sourceDigest){rmSync(fresh,{force:true});const reason=\x60the binary reported \x24{reported?.slice(0,12)??"no source digest"} instead of \x24{expect.sourceDigest.slice(0,12)} from its record\x60;''')
replace(''' const source=reported??expect?.sourceDigest??null;
 try{
  if(process.platform==="win32"&&existsSync(target))''',
''' const source=reported;
 if(identical){
  rmSync(fresh,{force:true});
  if(fileShaV1(target)!==digest)return {action:"refused",digest,sourceDigest:source,reason:"the installed binary changed during its self-check"};
  try{writeAtomic(digestFile,source??digest);writeGateV1(entry,{ok:true,sha256:digest,reason:""});}catch(error){return {action:"refused",digest,sourceDigest:source,reason:text(error)};}
  return {action:"current",digest,sourceDigest:source};
 }
 try{
  if(process.platform==="win32"&&existsSync(target))''')
replace(''' if(gate?.sha256===present&&(gate.ok===true||now-gate.atMs<limits.gateRetryMs))return gate.ok===true;
 const failure=await selfCheckV1(file,limits,environment);
 writeGateV1(entry,{ok:failure===undefined,sha256:present,reason:failure??""});''',
''' if(nativeGateQualifiedV1(gate,present))return true;
 if(gate?.ok===false&&gate.sha256===present&&now-gate.atMs<limits.gateRetryMs)return false;
 const failure=await selfCheckV1(file,limits,environment)??(fileShaV1(file)!==present?"the installed binary changed during its self-check":undefined);
 writeGateV1(entry,{ok:failure===undefined,sha256:present,reason:failure??""});''')

out=ticket/"🗑️generated"
name=relative.as_posix()
patch="".join(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),f"a/{name}",f"b/{name}"))
(out/"native-gate-evidence.patch").write_text(patch)
absolute=re.sub(r'((?:from\s*|import\s*\()["\x27])(\.\.?/[^"\x27]+)(["\x27])',lambda m:m[1]+str(((repo/relative).parent/m[2]).resolve())+m[3],new)
(out/"native-gate-candidate.mjs").write_text(absolute)
print("base",sha256(source).hexdigest(),"patch",sha256(patch.encode()).hexdigest())
