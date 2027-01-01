/** 🩺️ A full verification that is killed costs the next command only what changed: the manifest it started from is kept and every file of the tree is verified against it. */
import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {snapshotAcquireV1,snapshotBasePathsV1,type SnapshotAdvancePortsV1} from "../../🟦️.ts";
import {storeGateV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {snapshotTextV1} from "../../../📖️texts/🟦️.ts";
import cases from "./🧫️fixtures/cases.json" with {type:"json"};
import {keptPortsV1} from "./🔌️ports.ts";

const kept=new Date("2026-01-01T00:00:00Z");
const write=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const name=(index:number)=>`🧰️framework/a/f${String(index).padStart(2,"0")}.ts`;
const walk=(root:string,directory=root):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(found=>found.isDirectory()?walk(root,join(directory,found.name)):[relative(root,join(directory,found.name))]).sort();
const oracle=(root:string,paths:readonly string[]):string=>spawnSync("python3",["-I","-c","import hashlib,sys\nh=hashlib.sha256()\nfor p in sorted(sys.argv[2:]): h.update((p+'\\0'+hashlib.sha256(open(sys.argv[1]+'/'+p,'rb').read()).hexdigest()+'\\n').encode())\nprint('sha256:'+h.hexdigest())",root,...paths],{encoding:"utf8"}).stdout.trim();

const world=async(run:(world:Readonly<{directory:string;root:string;paths:ReturnType<typeof snapshotBasePathsV1>;next:(lane?:string)=>Promise<Readonly<{copied:number;digest:string;tree:string[];directory:string;rebuilt:readonly Readonly<{count:number;total?:number}>[]}>>}>)=>Promise<void>)=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-verify-"))),root=join(directory,"live");
 try{
  mkdirSync(join(directory,"store"),{recursive:true});await storeGateV1.settle(join(directory,"store"));
  for(let index=0;index<cases.files;index++)write(root,name(index),`export const v${index}=${index};\n`);
  utimesSync(join(root,cases.meanwhile.sameSize.replacedKeepingTime),kept,kept);
  write(root,"package.json","{}");write(root,"✏️s/Cargo.toml","[workspace]\n");
  appendFileSync((mkdirSync(join(directory,"store/v1/origins/g1-test/segments"),{recursive:true}),join(directory,"store/v1/origins/g1-test/segments/000000000001.jsonl")),JSON.stringify({version:1,hlc:"1-000000-g1-test",operation:"put",path:"seed.rs",sha256:"0".repeat(64),bytes:1,executable:false})+"\n");
  const ports=keptPortsV1(directory),paths=snapshotBasePathsV1(ports.base);
  const next=async(lane="next")=>{
   let copied=0;
   for(const found of readdirSync(ports.base))if(found.endsWith(".manifest.json")&&!found.startsWith("main."))rmSync(join(ports.base,found),{force:true});
   const rebuilt:{count:number;total?:number}[]=[];
   const options:SnapshotAdvancePortsV1={...keptPortsV1(directory),fresh:false,afterCopy:()=>{copied++;},wait:wait=>{if(wait.reason==="rebuild")rebuilt.push(wait);}};
   const receipt=(await snapshotAcquireV1({root,lane,mode:"root",base:ports.base,build:true},options))!;
   const base=copied;
   return {copied:base,digest:receipt.digest,tree:walk(paths.directory),directory:paths.directory,rebuilt};
  };
  await snapshotAcquireV1({root,lane:"warm",mode:"root",base:ports.base,build:true},ports);
  await run({directory,root,paths,next});
 }finally{rmSync(directory,{recursive:true,force:true});}
};
const edit=(root:string)=>{for(const [index,path] of cases.edited.entries())write(root,path,`export const edited=${index};\n`);};
const killed=(directory:string,marker?:string,copies=cases.killedAfterCopies)=>spawn(process.execPath,[join(import.meta.dir,"🔪️killed.ts"),directory,String(copies),...marker?[marker]:[]],{stdio:"ignore",env:{...process.env,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});
const ended=(child:ReturnType<typeof killed>)=>new Promise<string|null>(done=>child.on("exit",(_code,signal)=>done(signal)));
const sources=(root:string)=>walk(root);
const updating=(paths:ReturnType<typeof snapshotBasePathsV1>)=>(JSON.parse(readFileSync(paths.state,"utf8")) as {updating?:true}).updating;

test("killed in the middle of a full verification, the next command copies only what changed",()=>world(async({directory,root,paths,next})=>{
 edit(root);
 expect(await ended(killed(directory))).toBe("SIGKILL");
 expect(updating(paths)).toBe(true);
 const after=await next();
 expect(after.copied).toBeLessThanOrEqual(cases.edited.length*2);
 expect([after.tree,after.digest]).toEqual([sources(root),oracle(root,sources(root))]);
 expect([updating(paths),existsSync(paths.backup),after.rebuilt]).toEqual([undefined,false,[]]);
}),120000);

test("what changed, went and came during the interruption is all seen, and a damaged file of the tree is taken again",()=>world(async({directory,root,paths,next})=>{
 edit(root);
 expect(await ended(killed(directory))).toBe("SIGKILL");
 for(const [path,text] of Object.entries(cases.meanwhile.put))write(root,path,text);
 for(const path of cases.meanwhile.delete)rmSync(join(root,path));
 const {rewritten,replacedKeepingTime}=cases.meanwhile.sameSize,other=(path:string)=>readFileSync(join(root,path),"utf8").replace("export","EXPORT");
 writeFileSync(join(root,rewritten),other(rewritten));
 const replacement=join(directory,"replacement"),before=statSync(join(root,replacedKeepingTime),{bigint:true});
 writeFileSync(replacement,other(replacedKeepingTime));
 utimesSync(replacement,kept,kept);
 renameSync(replacement,join(root,replacedKeepingTime));
 const replaced=statSync(join(root,replacedKeepingTime),{bigint:true});
 expect([replaced.size,replaced.mtimeNs,replaced.ino===before.ino]).toEqual([before.size,before.mtimeNs,false]);
 const damaged=join(paths.directory,name(30)),size=statSync(damaged).size;
 writeFileSync(damaged,"x".repeat(size));utimesSync(damaged,new Date(0),new Date(0));
 write(paths.directory,"🧰️framework/a/left-over.ts","left over\n");
 const after=await next();
 expect(after.copied).toBeLessThan(cases.files/2);
 expect([after.tree,after.digest]).toEqual([sources(root),oracle(root,sources(root))]);
 for(const path of [name(30),rewritten,replacedKeepingTime])expect(readFileSync(join(after.directory,path),"utf8")).toBe(readFileSync(join(root,path),"utf8"));
}),120000);

test.each(["missing","damaged"])("with the kept manifest %s the whole snapshot is taken again, and it is right",kind=>world(async({directory,root,paths,next})=>{
 edit(root);
 expect(await ended(killed(directory))).toBe("SIGKILL");
 if(kind==="missing")rmSync(paths.backup,{force:true});else writeFileSync(paths.backup,"{not a manifest");
 const after=await next();
 expect(after.copied).toBeGreaterThanOrEqual(cases.files);
 const last=after.rebuilt.at(-1)!;
 expect([last.count,last.total,after.rebuilt[0]!.count]).toEqual([after.copied,after.copied,0]);
 for(const [language,line] of [["en",`${last.count} of ${last.total} files`],["de",`${last.count} von ${last.total} Dateien`]] as const)expect(snapshotTextV1(language,"wait.rebuild",{count:last.count,total:last.total!,seconds:1})).toContain(line);
 expect([after.tree,after.digest]).toEqual([sources(root),oracle(root,sources(root))]);
}),120000);

test("a cold rebuild fills every file digest and reports all copies",()=>world(async({directory,root,next})=>{
 rmSync(join(directory,"base"),{recursive:true,force:true});mkdirSync(join(directory,"base"));
 const expected=sources(root),after=await next();
 expect([after.copied,after.tree,after.digest]).toEqual([expected.length,expected,oracle(root,expected)]);
 expect([after.rebuilt[0]!.count,after.rebuilt.at(-1)!.count,after.rebuilt.at(-1)!.total]).toEqual([0,expected.length,expected.length]);
}),120000);

test("a rebuild killed twice keeps its progress: the third command takes only what is left and what changed, and counts the whole",()=>world(async({directory,root,paths,next})=>{
 const total=sources(root).length,taken=cases.killedAfterCopies*5;
 rmSync(join(directory,"base"),{recursive:true,force:true});
 for(let run=0;run<2;run++)expect(await ended(killed(directory,undefined,taken))).toBe("SIGKILL");
 edit(root);rmSync(join(root,name(20)));
 const after=await next(),kept=(taken-1)*2;
 expect(after.copied).toBeGreaterThanOrEqual(total-1-kept);
 expect(after.copied).toBeLessThanOrEqual(total-kept+cases.edited.length);
 expect([after.tree,after.digest]).toEqual([sources(root),oracle(root,sources(root))]);
 const last=after.rebuilt.at(-1)!;
 expect([last.count,last.total]).toEqual([total-1,total-1]);
 expect(after.rebuilt[0]!.count).toBeGreaterThanOrEqual(kept-cases.edited.length-1);
 expect(existsSync(join(dirname(paths.manifest),"main.progress.jsonl"))).toBe(false);
}),120000);

test("two captures at once after the kill: one recovers while the other begins, and both are right",()=>world(async({directory,root,next})=>{
 edit(root);
 expect(await ended(killed(directory))).toBe("SIGKILL");
 const both=await Promise.all([next("next"),next("other")]);
 expect(both[0]!.copied+both[1]!.copied).toBeLessThanOrEqual(cases.edited.length*2);
 for(const after of both)expect([after.tree,after.digest,after.rebuilt]).toEqual([sources(root),oracle(root,sources(root)),[]]);
}),120000);

test("a second command that waits while the first is killed recovers and copies only what changed",()=>world(async({directory,root,next})=>{
 edit(root);
 const marker=join(directory,"held"),child=killed(directory,marker),end=ended(child);
 while(!existsSync(marker))await new Promise(done=>setTimeout(done,50));
 const [after,signal]=await Promise.all([next(),end]);
 expect(signal).toBe("SIGKILL");
 expect(after.copied).toBeLessThanOrEqual(cases.edited.length*2);
 expect([after.tree,after.digest]).toEqual([sources(root),oracle(root,sources(root))]);
}),120000);
