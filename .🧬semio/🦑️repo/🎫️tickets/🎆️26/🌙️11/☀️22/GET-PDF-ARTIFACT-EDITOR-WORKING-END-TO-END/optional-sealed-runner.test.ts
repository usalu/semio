import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtemp,mkdir,writeFile,rm,symlink} from "node:fs/promises";
import {join,resolve} from "node:path";
import index from "./optional-sealed-index.json";
import {optionalPlan,readCase,sameIdentity,readRegular} from "./optional-sealed-runner-plan.mjs";
const args=["--site","candidate","--release","rel7","--run","r261228","--cases","empty-export,svg-task"];
test("plan requires explicit scoped unique cases and does not execute by default",()=>{
 const plan=optionalPlan(args,index);expect(plan.action).toBe("plan");expect(plan.cases.map((x:any)=>x.run)).toEqual(["r261228-00","r261228-01"]);expect(optionalPlan([...args,"--execute"],index).action).toBe("execute");expect(optionalPlan([...args,"--verify"],index).action).toBe("verify");expect(()=>optionalPlan([...args,"--execute","--verify"],index)).toThrow();
 for(const bad of [
  ["--site","../x","--release","rel7","--run","ok","--cases","empty-export"],
  ["--site","x","--release","../rel7","--run","ok","--cases","empty-export"],
  ["--site","x","--release","rel7","--run","../bad","--cases","empty-export"],
  ["--site","x","--release","rel7","--run","ok","--cases","empty-export,empty-export"],
  ["--site","x","--release","rel7","--run","ok","--cases","../empty-export"],
  ["--site","x","--release","rel7","--run","ok","--cases","jpeg-png"],
  ["--site","x","--release","rel7","--run","ok"],
  [...args,"--run","other"],[...args,"--execute","--execute"]
 ])expect(()=>optionalPlan(bad,index)).toThrow();
 expect(()=>optionalPlan(args,{...index,cases:[...index.cases,{...index.cases[0]}]})).toThrow();
 expect(()=>optionalPlan(args,{...index,cases:index.cases.map((c:any,i:number)=>i?c:{...c,script:"../bad-sealed.ts"})})).toThrow();
});
test("physical exact identity and timing are required",async()=>{
 const root=await mkdtemp(join(import.meta.dir,"🗑️generated","optional-runner-test-")),dir=join(root,"r-00"),browser=join(dir,"browser");await mkdir(browser,{recursive:true});
 const identity={sha256:"1".repeat(64),captureSha256:"2".repeat(64)},site=resolve("candidate"),c={id:"svg-task",run:"r-00"};
 const rows=["en","de"].flatMap(l=>[{step:l+": SVG export with optional task observation",pass:true,evidence:{timing:l==="en"?"cancelled":"inconclusive"}},{step:l+" SVG task: no console errors beyond known noise",pass:true,evidence:{faults:[],intended:[]}}]);
 const digest=(s:string)=>createHash("sha256").update(s).digest("hex"),artifact=join(browser,"artifact.svg");
 const terminal={site,identity,childExit:0,pass:true,evidence:{pass:true,artifacts:[{path:artifact,sha256:digest("asset")}],journeySha256:digest(JSON.stringify(rows))},error:""};
 try{
  for(const name of ["seal-before.json","seal-after.json"])await writeFile(join(dir,name),JSON.stringify(identity));
  await writeFile(artifact,"asset");await writeFile(join(dir,"terminal.json"),JSON.stringify(terminal));await writeFile(join(browser,"journey.json"),JSON.stringify(rows));
  expect((await readCase(root,c,identity,site,0)).status).toBe("inconclusive");
  rows[2]!.evidence.timing="cancelled";await writeFile(join(browser,"journey.json"),JSON.stringify(rows));terminal.evidence.journeySha256=digest(JSON.stringify(rows));await writeFile(join(dir,"terminal.json"),JSON.stringify(terminal));expect((await readCase(root,c,identity,site,0)).status).toBe("passed");
  await writeFile(artifact,"tampered");await expect(readCase(root,c,identity,site,0)).rejects.toThrow();await writeFile(artifact,"asset");
  terminal.evidence.artifacts[0]!.path=join(dir,"outside.svg");await writeFile(join(dir,"terminal.json"),JSON.stringify(terminal));await expect(readCase(root,c,identity,site,0)).rejects.toThrow();terminal.evidence.artifacts[0]!.path=artifact;await writeFile(join(dir,"terminal.json"),JSON.stringify(terminal));await rm(artifact);await symlink(join(dir,"seal-before.json"),artifact);await expect(readCase(root,c,identity,site,0)).rejects.toThrow();await rm(artifact);await writeFile(artifact,"asset");
  await writeFile(join(dir,"seal-after.json"),JSON.stringify({...identity,sha256:"3".repeat(64)}));await expect(readCase(root,c,identity,site,0)).rejects.toThrow();await writeFile(join(dir,"seal-after.json"),JSON.stringify(identity));
  await expect(readCase(root,c,identity,site,1)).rejects.toThrow();await expect(readCase(root,c,identity,resolve("other"),0)).rejects.toThrow();
  await rm(join(dir,"seal-after.json"));await symlink(join(dir,"seal-before.json"),join(dir,"seal-after.json"));await expect(readCase(root,c,identity,site,0)).rejects.toThrow();
  await expect(readRegular(join(dir,"missing"))).rejects.toThrow();expect(sameIdentity(identity,{...identity,captureSha256:"3".repeat(64)})).toBe(false);
 }finally{await rm(root,{recursive:true,force:true})}
});
test("crop escape uses its actual nested fixture and terminal contract",async()=>{
 const root=await mkdtemp(join(import.meta.dir,"🗑️generated","optional-crop-test-")),dir=join(root,"r-00"),browser=join(dir,"browser"),nested=join(browser,"crop-escape-en");await mkdir(nested,{recursive:true});
 const identity={sha256:"1".repeat(64),captureSha256:"2".repeat(64)},site=resolve("candidate"),c={id:"crop-escape",run:"r-00"},digest=(x:string)=>createHash("sha256").update(x).digest("hex"),artifact=join(nested,"initial.pdf"),body="[]";
 const terminal={site,siteIdentity:identity,childExit:0,evidence:{pass:true,artifacts:[{path:artifact,sha256:digest("fixture")}],journeySha256:digest(body)},siteError:"",pass:true};
 try{for(const n of ["seal-before.json","seal-after.json"])await writeFile(join(dir,n),JSON.stringify(identity));await writeFile(join(dir,"terminal.json"),JSON.stringify(terminal));await writeFile(join(browser,"journey.json"),body);await writeFile(artifact,"fixture");expect((await readCase(root,c,identity,site,0)).status).toBe("passed");
  terminal.siteError="bad";await writeFile(join(dir,"terminal.json"),JSON.stringify(terminal));await expect(readCase(root,c,identity,site,0)).rejects.toThrow();terminal.siteError="";terminal.siteIdentity={...identity,sha256:"3".repeat(64)};await writeFile(join(dir,"terminal.json"),JSON.stringify(terminal));await expect(readCase(root,c,identity,site,0)).rejects.toThrow();
  terminal.siteIdentity=identity;await writeFile(join(dir,"terminal.json"),JSON.stringify(terminal));await rm(nested,{recursive:true});await symlink(dir,nested);await expect(readCase(root,c,identity,site,0)).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true})}
});
test("native capability inconclusive stays distinct from a pass",async()=>{
 const root=await mkdtemp(join(import.meta.dir,"🗑️generated","optional-touch-test-")),dir=join(root,"r-00"),browser=join(dir,"browser");await mkdir(browser,{recursive:true});
 const identity={sha256:"1".repeat(64),captureSha256:"2".repeat(64)},site=resolve("candidate"),c={id:"touch-hit",run:"r-00"},modes=["desktop","touch-native","touch-diagnostic"];
 const rows=["en","de"].flatMap(l=>modes.flatMap(m=>[{step:l+" "+m+": double click text identity",pass:m!=="touch-native",evidence:m==="touch-native"?{status:"inconclusive",error:"Error: browser did not produce trusted touch dblclick"}:{phase:"complete",status:"passed"}},{step:l+" "+m+" touch hit: no console errors beyond known noise",pass:true,evidence:{faults:[],intended:[]}}]));
 try{for(const name of ["seal-before.json","seal-after.json"])await writeFile(join(dir,name),JSON.stringify(identity));await writeFile(join(dir,"terminal.json"),JSON.stringify({site,identity,childExit:1,pass:false,evidence:{pass:false},error:""}));await writeFile(join(browser,"journey.json"),JSON.stringify(rows));
  const result=await readCase(root,c,identity,site,1);expect(result.status).toBe("inconclusive");expect(result.artifactPassed).toBe(false);
  rows[1]!.pass=false;await writeFile(join(browser,"journey.json"),JSON.stringify(rows));expect((await readCase(root,c,identity,site,1)).status).toBe("failed");
 }finally{await rm(root,{recursive:true,force:true})}
});

test("real site admission rejects changed inventory and distinguishes foreign capture",async()=>{
 const {snapshotSite,admitAcceptanceSite}=await import("./static-site-seal.mjs");
 const root=await mkdtemp(join(import.meta.dir,"🗑️generated","optional-site-test-")),site=join(root,"site");await mkdir(site);
 try{await writeFile(join(site,"index.html"),"original");const identity=await snapshotSite(site,"a".repeat(64)),seal={...identity,site:"site"};const proof=await admitAcceptanceSite(site,seal);expect(sameIdentity(proof.identity,identity)).toBe(true);
  const foreign=await admitAcceptanceSite(site,{...seal,captureSha256:"b".repeat(64)});expect(sameIdentity(foreign.identity,proof.identity)).toBe(false);
  await writeFile(join(site,"index.html"),"changed");await expect(proof.assertUnchanged()).rejects.toThrow();await expect(admitAcceptanceSite(site,seal)).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true})}
});
