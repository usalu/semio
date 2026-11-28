"""serve-claim lane: overlay proof of a stage for idle fleet workers. Writes <out>/p-<digest>/ (manifest, content-addressed blobs of the staged bytes, a bun test file) inside the checkout; on a worker the test builds the production land overlay (live + stage), runs the land typecheck over the staged scripts, then runs each staged test file with `bun test` inside the overlay, so schema, fixture and oracle paths stay as they will be live.
usage (cwd = checkout): python3 make-proof.py <out-dir-inside-checkout> <test-level> typecheck|tests <stage-dir>... ; prints the proof test file."""
import hashlib,json,os,sys
ROOT=os.getcwd();out=os.path.abspath(sys.argv[1]);level=sys.argv[2];typecheck=sys.argv[3]=="typecheck";stages=sys.argv[4:]
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land"
entries=[];blobs={}
for s in stages:
    tree=os.path.join(s,"tree");bases=json.load(open(os.path.join(s,"stage.json")))["bases"]
    for dp,_,fs in os.walk(tree):
        for f in sorted(fs):
            src=os.path.join(dp,f);rel=os.path.relpath(src,tree);data=open(src,"rb").read();sha=hashlib.sha256(data).hexdigest()
            blobs[sha]=data;entries.append({"path":rel,"op":"write","base":bases.get(rel),"after":sha})
tests=sorted(e["path"] for e in entries if e["path"].endswith("🧪️tests/🟦️.ts"))
stamp=hashlib.sha256(json.dumps([entries,level,typecheck],sort_keys=True).encode()).hexdigest()
p=os.path.join(out,"p-"+stamp[:10]);os.makedirs(os.path.join(p,"blobs"))
for sha,data in blobs.items(): open(os.path.join(p,"blobs",sha),"wb").write(data)
json.dump({"entries":entries,"tests":tests,"level":level,"typecheck":typecheck},open(os.path.join(p,"manifest.json"),"w"),ensure_ascii=False)
def rel(target):
    r=os.path.relpath(os.path.join(ROOT,B,target),p);return r if r.startswith(".") else "./"+r
test='''// manifest %s
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {dirname,join} from "node:path";
import {landBuildOverlayV1,landCheckedScriptsV1,landTypecheckV1} from "%s";
import {landCacheDirectoryV1,landOverlayBaseV1,readLandPolicyV1} from "%s";
import manifest from "./manifest.json" with {type:"json"};

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();

test("staged files type-check and staged tests pass inside the overlay of the live checkout",async()=>{
 const limits=readLandPolicyV1(),base=landOverlayBaseV1(checkout,process.env,limits);
 mkdirSync(base,{recursive:true});
 const overlay=mkdtempSync(join(base,"sc-")),bytes=new Map<string,Uint8Array>();
 try{
  for(const row of manifest.entries)bytes.set(row.path,readFileSync(join(import.meta.dir,"blobs",row.after)));
  const changeset={stage:{version:1 as const,id:"proof",lane:"proof",title:"",bases:Object.fromEntries(manifest.entries.map(row=>[row.path,row.base??null])),deletes:[]},entries:manifest.entries.map(row=>({path:row.path,op:"write" as const,base:row.base??null,after:row.after,area:"proof"})),bytes};
  await landBuildOverlayV1(checkout,overlay,changeset,{},limits);
  const scripts=landCheckedScriptsV1(overlay,changeset,landCacheDirectoryV1(checkout,process.env,limits),limits);
  const typed=manifest.typecheck?await landTypecheckV1(overlay,scripts,"en"):{passed:true,lines:["skipped"]};
  console.log("[proof] typecheck "+(typed.passed?"passed":"failed")+" over "+scripts.length+" scripts\\n"+typed.lines.slice(0,80).join("\\n"));
  const runs=manifest.typecheck?[]:manifest.tests.map(file=>{const run=spawnSync(process.execPath,["test","--timeout","300000",join(overlay,file)],{cwd:overlay,encoding:"utf8",env:{...process.env,SEMIO_TEST_LEVEL:manifest.level},maxBuffer:1<<26});console.log("[proof] "+file+" exit "+run.status+"\\n"+(run.stdout+run.stderr).slice(-12000));return run.status;});
  expect(typed.passed,typed.lines.join("\\n")).toBe(true);
  expect(runs).toEqual(manifest.typecheck?[]:manifest.tests.map(()=>0));
 }finally{rmSync(overlay,{recursive:true,force:true});}
},3600000);
'''%(stamp,rel("🔬️gates/🟦️.ts"),rel("🟦️.ts"))
open(os.path.join(p,"🟦️.ts"),"w",encoding="utf8").write(test)
print(os.path.relpath(os.path.join(p,"🟦️.ts"),ROOT))
