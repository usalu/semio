"""H172 (cumulative variant of H155): typecheck proof of any stages without slice 1: writes <out>/tc/ (a bun test file, manifest.json and content-addressed blobs of the ORIGINAL staged bytes) inside the checkout, so an idle worker's `repo test-file` builds the overlay of live + stage with the production overlay builder and runs the real land typecheck on the staged scripts there.
usage (cwd = checkout): python3 make-typecheck-proof.py <out-dir-inside-checkout> <stage-dir>... ; prints the proof test file. The folder is named by the digest of the build (tc-<digest>), never reused: a replica that still holds an older build of the same path must not overwrite a newer one. Remove <out> at the end. Run it through offload-proof.ts like any proof test file; make-stage-proof.py clears <out>, so run it BEFORE this one."""
import hashlib,json,os,shutil,sys
ROOT=os.getcwd();out=os.path.abspath(sys.argv[1]);stages=sys.argv[2:]
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land"
entries=[];blobs={};final={}
for s in stages:
    tree=os.path.join(s,"tree")
    for dp,_,fs in os.walk(tree):
        for f in sorted(fs):
            src_=os.path.join(dp,f);final[os.path.relpath(src_,tree)]=src_
for rel,src_ in sorted(final.items()):
    data=open(src_,"rb").read();sha=hashlib.sha256(data).hexdigest();blobs[sha]=data
    live=os.path.join(ROOT,rel)
    base=hashlib.sha256(open(live,"rb").read()).hexdigest() if os.path.isfile(live) else None
    entries.append({"path":rel,"op":"write","base":base,"after":sha})
stamp=hashlib.sha256(json.dumps(entries,sort_keys=True).encode()).hexdigest()
tc=os.path.join(out,"tc-"+stamp[:10]);os.makedirs(os.path.join(tc,"blobs"))
for sha,data in blobs.items(): open(os.path.join(tc,"blobs",sha),"wb").write(data)
json.dump({"entries":entries},open(os.path.join(tc,"manifest.json"),"w"),ensure_ascii=False)
def rel(target):
    r=os.path.relpath(os.path.join(ROOT,B,target),tc);return r if r.startswith(".") else "./"+r
test='''// manifest %s: the digest of this file names the build, so a worker waits for the matching replica of the folder
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {dirname,join} from "node:path";
import {landBuildOverlayV1,landCheckedScriptsV1,landTypecheckV1} from "%s";
import {landCacheDirectoryV1,landOverlayBaseV1,readLandPolicyV1} from "%s";
import manifest from "./manifest.json" with {type:"json"};

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();

test("the staged files type-check in the overlay of the live checkout with the staged bytes",async()=>{
 const limits=readLandPolicyV1(),base=landOverlayBaseV1(checkout,process.env,limits);
 mkdirSync(base,{recursive:true});
 const overlay=mkdtempSync(join(base,"tc-")),bytes=new Map<string,Uint8Array>();
 try{
  for(const row of manifest.entries)bytes.set(row.path,readFileSync(join(import.meta.dir,"blobs",row.after)));
  const changeset={stage:{version:1 as const,id:"proof",lane:"proof",title:"",bases:Object.fromEntries(manifest.entries.map(row=>[row.path,row.base??null])),deletes:[]},entries:manifest.entries.map(row=>({path:row.path,op:"write" as const,base:row.base??null,after:row.after,area:"proof"})),bytes};
  await landBuildOverlayV1(checkout,overlay,changeset,{},limits);
  const scripts=landCheckedScriptsV1(overlay,changeset,landCacheDirectoryV1(checkout,process.env,limits),limits);
  expect(scripts.length).toBeGreaterThan(0);
  const result=await landTypecheckV1(overlay,scripts,"en");
  console.log("checked "+scripts.length+" scripts");
  expect(result.passed,result.lines.join("\\n")).toBe(true);
 }finally{rmSync(overlay,{recursive:true,force:true});}
},3600000);
'''%(stamp,rel("🔬️gates/🟦️.ts"),rel("🟦️.ts"))
open(os.path.join(tc,"🟦️.ts"),"w",encoding="utf8").write(test)
print(os.path.relpath(os.path.join(tc,"🟦️.ts"),ROOT))
