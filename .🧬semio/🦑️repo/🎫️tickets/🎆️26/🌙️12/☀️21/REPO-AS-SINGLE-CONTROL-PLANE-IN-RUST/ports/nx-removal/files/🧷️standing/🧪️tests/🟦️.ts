import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{lockRemovalsV1,presentInstallRemovalsV1}from"../🟦️.ts";
import corpus from"./🔣️.json"with{type:"json"};

const MODEL=`
import json,sys
previous,next_=json.load(sys.stdin)
within=lambda n,p: all(k in (p or {}) and p[k]==v for k,v in (n or {}).items())
sections=("dependencies","devDependencies","optionalDependencies","peerDependencies")
covered=previous.get("lockfileVersion")==next_.get("lockfileVersion") and previous.get("overrides")==next_.get("overrides") and within(next_.get("packages"),previous.get("packages")) and within(next_.get("patchedDependencies"),previous.get("patchedDependencies")) and set(next_.get("trustedDependencies",[]))<=set(previous.get("trustedDependencies",[])) and all(name in previous.get("workspaces",{}) and all(within(value.get(s),previous["workspaces"][name].get(s)) for s in sections) for name,value in next_.get("workspaces",{}).items())
print(json.dumps(sorted(set(previous.get("packages",{}))-set(next_.get("packages",{}))) if covered else None))
`;
const commas=(value:unknown)=>JSON.stringify(value,null,1).replace(/([^\[{,\s])(\n\s*[}\]])/gu,"$1,$2");

for(const row of corpus.cases)test(row.name,()=>{
 const next={...corpus.base,...row.next};
 expect(lockRemovalsV1(commas(corpus.base),commas(next))??null).toEqual(row.removed);
 const independent=spawnSync(process.env.SEMIO_TEST_PYTHON_BINARY??"python3",["-I","-c",MODEL],{input:JSON.stringify([corpus.base,next]),encoding:"utf8"});
 expect(JSON.parse(independent.stdout)).toEqual(row.removed);
});

test("the installed generation stands only while it is complete and holds every direct dependency",()=>{
 const root=mkdtempSync(join(tmpdir(),"standing-"));
 try{
  const checkout=join(root,"c"),stage=join(root,"j");
  for(const directory of[checkout,join(stage,"node_modules","a"),join(stage,"patches")])mkdirSync(directory,{recursive:true});
  const next={...corpus.base,...corpus.cases[1]!.next};
  writeFileSync(join(stage,"bun.lock"),commas(corpus.base));writeFileSync(join(checkout,"bun.lock"),commas(next));
  for(const directory of[stage,checkout])writeFileSync(join(directory,"package.json"),"{}");
  symlinkSync(join(stage,"node_modules"),join(checkout,"node_modules"),"junction");
  expect(presentInstallRemovalsV1(checkout)).toBeUndefined();
  writeFileSync(join(stage,"bindings.json"),"{}");
  expect(presentInstallRemovalsV1(checkout)).toBeUndefined();
  writeFileSync(join(stage,"node_modules","a","package.json"),"{}");
  expect(presentInstallRemovalsV1(checkout)).toEqual(["nx"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
