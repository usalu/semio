/** 🧪️ The lock correction against its language-agnostic fixtures; when the pinned toolchain is installed, Cargo itself is the third-party judge of every expected lock.
 * @see ./🧫️fixtures/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {lockCorrectionV1,lockOutsideV1,lockRootedV1,lockSaidV1,lockToolchainV1,lockUnionV1,type LockRequestV1} from "../🟦️.ts";
import {lockFetchIndexV1} from "../../🔒️lock-watch/🗂️index/🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};

type Edits=readonly (readonly string[])[];
const repository=join(import.meta.dir,"..","..","..","..","..","..","..");
const scratch:string[]=[];
const temporary=():string=>{const path=mkdtempSync(join(tmpdir(),"lock-correction-test-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const edited=(edits:Edits):Map<string,string>=>{
 const files=new Map(Object.entries(fixtures.tree));
 for(const[path,old,fresh]of edits){const text=files.get(path!)!;expect(text).toContain(old!);files.set(path!,text.replace(old!,()=>fresh!));}
 return files;
};
function checkout(edits:Edits){
 const root=temporary(),files=edited(edits);
 for(const[path,text]of files){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
 for(const path of files.keys())if(path.endsWith("Cargo.toml"))writeFileSync(join(root,dirname(path),"lib.rs"),"");
 return {root,files};
}
const overlayOf=(edits:Edits):ReadonlyMap<string,string>=>new Map([...edited(edits)].filter(([path,text])=>text!==(fixtures.tree as Record<string,string>)[path]));
const cargoHome=(crates:readonly string[]=[]):string=>{
 const home=temporary(),index=join(home,"registry","index","index.crates.io-1949cf8c6b5b557f");
 mkdirSync(join(index,".cache"),{recursive:true});
 writeFileSync(join(index,"config.json"),JSON.stringify({dl:"https://static.crates.io/crates",api:"https://crates.io"}));
 for(const name of crates){
  const folder=join(index,".cache",name.slice(0,2),name.slice(2,4));
  mkdirSync(folder,{recursive:true});
  writeFileSync(join(folder,name),`\u0003\u0002\u0000\u0000\u0000etag: x\u00001.0.0\u0000${JSON.stringify({name,vers:"1.0.0",deps:[],cksum:"0".repeat(64),features:{},yanked:false})}\u0000`);
 }
 return home;
};
const toolchain=(()=>{try{return lockToolchainV1(repository);}catch{return undefined;}})();
const correct=(request:Omit<LockRequestV1,"tools">)=>lockCorrectionV1({tools:toolchain!,milliseconds:60_000,...request});

test("only outside packages that differ are named",()=>{for(const row of fixtures.outside)expect(lockOutsideV1(row.before,row.after)).toEqual(row.differs);});

test("Cargo is only asked where the folder is certainly the root",()=>{for(const row of fixtures.roots)expect(lockRootedV1(row.manifest,row.above)).toBe(row.rooted);});

test("Cargo's answer is read as a verdict",()=>{for(const row of fixtures.verdicts)expect(lockSaidV1(row.status,row.errors).verdict).toBe(row.verdict as never);});

for(const row of fixtures.corrections)test.skipIf(!toolchain)(`Cargo corrects: ${row.name}`,async()=>{
 const{root,files}=checkout(row.edits),expected=row.expected as Record<string,string>,found=await correct({root,workspaces:Object.keys(expected),homes:[cargoHome()]});
 for(const[workspace,text]of Object.entries(expected)){
  expect(found.get(workspace)).toEqual({verdict:"fits",lock:text,outside:[],detail:""});
  expect(readFileSync(join(root,workspace,"Cargo.lock"),"utf8")).toBe(files.get(workspace+"/Cargo.lock")!);
 }
},60_000);

test.skipIf(!toolchain)("an overlay, as a map or as a stage folder, is corrected without touching the checkout",async()=>{
 const row=fixtures.corrections[0]!,{root,files}=checkout([]),overlay=overlayOf(row.edits),stage=temporary();
 for(const[path,text]of overlay){mkdirSync(dirname(join(stage,"tree",path)),{recursive:true});writeFileSync(join(stage,"tree",path),text);}
 writeFileSync(join(stage,"stage.json"),JSON.stringify({version:1,id:"x",bases:Object.fromEntries([...overlay.keys()].map(path=>[path,null])),deletes:[]}));
 for(const given of [overlay,stage])for(const[workspace,text]of Object.entries(row.expected))expect((await correct({root,workspaces:[workspace],overlay:given,homes:[cargoHome()]})).get(workspace)!.lock).toBe(text as string);
 for(const[path,text]of files)expect(readFileSync(join(root,path),"utf8")).toBe(text);
},60_000);

test.skipIf(!toolchain)("a correction that needs an outside package is named, one no index knows is not judged",async()=>{
 const{root,files}=checkout(fixtures.outsideEdits),steps:string[]=[];
 expect((await correct({root,workspaces:["app"],homes:[cargoHome()]})).get("app")!.verdict).toBe("unjudged");
 expect((await correct({root,workspaces:["app"],homes:[cargoHome(["serde"])],progress:step=>steps.push(`${step.phase} ${step.done}/${step.total} ${step.workspace}`)})).get("app")).toMatchObject({verdict:"outside",outside:["+serde 1.0.0"]});
 expect(steps).toEqual(["laying 0/1 app","correcting 0/1 app","correcting 1/1 app"]);
 expect(readFileSync(join(root,"app","Cargo.lock"),"utf8")).toBe(files.get("app/Cargo.lock")!);
},60_000);

test.skipIf(!toolchain)("a lock beside a member is never written",async()=>{
 const{root,files}=checkout([]);
 writeFileSync(join(root,"app","shell","Cargo.lock"),"version = 4\n");
 expect((await correct({root,workspaces:["app/shell"],homes:[cargoHome()]})).get("app/shell")).toMatchObject({verdict:"unjudged",detail:"not-root"});
 expect(readFileSync(join(root,"app","Cargo.lock"),"utf8")).toBe(files.get("app/Cargo.lock")!);
},60_000);

test.skipIf(process.platform==="win32")("an abort ends Cargo within a second",async()=>{
 const{root}=checkout([]),slow=join(temporary(),"cargo"),abort=new AbortController();
 writeFileSync(slow,"#!/bin/sh\nexec sleep 60\n");
 chmodSync(slow,0o755);
 const running=lockCorrectionV1({root,workspaces:["app"],homes:[cargoHome()],tools:{cargo:slow,rustc:slow},signal:abort.signal});
 await Bun.sleep(200);
 const began=performance.now();
 abort.abort();
 await expect(running).rejects.toThrow();
 expect(performance.now()-began).toBeLessThan(1000);
});

test("the union of two indexes holds the versions of both",async()=>{
 const home=(versions:string[],extra?:string):string=>{
  const path=temporary(),cache=join(path,"registry","index","i",".cache","se","rd");
  mkdirSync(cache,{recursive:true});
  writeFileSync(join(cache,"serde"),"\u0003\u0002\u0000\u0000\u0000etag\0"+versions.map(version=>version+"\0{"+version+"}\0").join(""));
  if(extra)writeFileSync(join(cache,extra),"x");
  return path;
 };
 const union=await lockUnionV1(join(temporary(),"union"),[home(["1.0.0"]),home(["1.0.0","1.0.1"],"other")]),folder=join(union,"registry","index","i",".cache","se","rd");
 expect(readFileSync(join(folder,"serde"),"latin1").split("\0").filter(part=>/^\d/u.test(part))).toEqual(["1.0.0","1.0.1"]);
 expect(existsSync(join(folder,"other"))).toBe(true);
});

test.skipIf(!toolchain)("Cargo reads the index file the watch fetched",async()=>{
 const{root}=checkout(fixtures.outsideEdits),home=temporary(),line=JSON.stringify({name:"serde",vers:"1.0.0",deps:[],cksum:"0".repeat(64),features:{},yanked:false});
 await lockFetchIndexV1(home,"https://index.crates.io","serde",new AbortController().signal,async()=>({status:200,etag:"e",body:line+"\n"}));
 expect((await correct({root,workspaces:["app"],homes:[home]})).get("app")).toMatchObject({verdict:"outside",outside:["+serde 1.0.0"]});
},60_000);

test.skipIf(!toolchain)("a config above the folders that names a missing compiler wrapper does not reach Cargo",async()=>{
 const{root}=checkout([]),above=temporary(),before=process.env.TMPDIR;
 mkdirSync(join(above,".cargo"));
 writeFileSync(join(above,".cargo","config.toml"),'[build]\nrustc-wrapper = "no-such-wrapper"\nrustc-workspace-wrapper = "no-such-wrapper"\n');
 const home=join(above,"home");
 mkdirSync(join(home,"registry","index"),{recursive:true});
 process.env.TMPDIR=above;
 try{expect((await correct({root,workspaces:["app"],homes:[home]})).get("app")).toMatchObject({verdict:"fits",detail:""});}
 finally{if(before===undefined)delete process.env.TMPDIR;else process.env.TMPDIR=before;}
},60_000);
