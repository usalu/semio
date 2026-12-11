import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {expect,test} from "bun:test";
import {cpSync,linkSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {cp} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {landCloneTreeV1} from "../../../🚉️land/🪟️overlay/🟦️.ts";
import {snapshotCloneDirectoryNativeV1,snapshotCloneTreeV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch=(run:(root:string)=>Promise<void>)=>async()=>{const root=mkdtempSync(join(tmpdir(),"semio-copy-"));try{await run(root);}finally{rmSync(root,{recursive:true,force:true});}};
const write=(root:string,path:string,value:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),value);};

test("Windows partitioned copy agrees with baseline and SQLite fixture",scratch(async root=>{
 const source=join(root,"source"),baseline=join(root,"baseline"),target=join(root,"target");mkdirSync(source);
 for(const [path,value] of vectors.entries)write(source,path!,value!);
 utimesSync(join(source,"root.txt"),new Date("2001-01-01T00:00:00Z"),new Date("2001-01-01T00:00:00Z"));
 linkSync(join(source,"root.txt"),join(source,"hardlink.txt"));
 const external=join(root,"external");mkdirSync(external);write(external,"held.txt","outside");
 symlinkSync(external,join(source,"junction"),"junction");
 let fileLink=true;try{symlinkSync("root.txt",join(source,"file-link"),"file");}catch(error){if((error as NodeJS.ErrnoException).code!=="EPERM")throw error;fileLink=false;}
 await landCloneTreeV1(source,baseline,undefined,"win32");await snapshotCloneTreeV1(source,target,undefined,{platform:"win32"});
 const query="import json,sqlite3,sys; v=json.load(open(sys.argv[1],encoding='utf-8')); db=sqlite3.connect(':memory:'); db.execute('create table e(path text,value text)'); db.executemany('insert into e values(?,?)',v['entries']); print(json.dumps(db.execute('select path,value from e order by path').fetchall()))";
 const ref=Bun.spawnSync([requireTestToolV1("python"),"-c",query,fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 expect(ref.exitCode).toBe(0);
 for(const [path,value] of JSON.parse(ref.stdout.toString())){expect(readFileSync(join(target,path),"utf8")).toBe(value);expect(readFileSync(join(target,path))).toEqual(readFileSync(join(baseline,path)));}
 expect(readlinkSync(join(target,"junction"))).toBe(readlinkSync(join(baseline,"junction")));
 if(fileLink)expect(readlinkSync(join(target,"file-link"))).toBe(readlinkSync(join(baseline,"file-link")));
 expect(readFileSync(join(target,"hardlink.txt"))).toEqual(readFileSync(join(baseline,"hardlink.txt")));
 expect(statSync(join(target,"root.txt")).mode&0o777).toBe(statSync(join(baseline,"root.txt")).mode&0o777);
 expect(Math.abs(statSync(join(target,"root.txt")).mtimeMs-statSync(join(baseline,"root.txt")).mtimeMs)).toBeLessThan(120000);
 expect(statSync(target).mode&0o777).toBe(statSync(baseline).mode&0o777);
}));

test("an existing target uses baseline replacement",scratch(async root=>{
 const source=join(root,"source"),target=join(root,"target");mkdirSync(source);mkdirSync(target);write(source,"new.txt","new");write(target,"old.txt","old");
 await snapshotCloneTreeV1(source,target,undefined,{platform:"win32",copy:async()=>{throw Error("partitioned an existing target");}});
 expect(readFileSync(join(target,"new.txt"),"utf8")).toBe("new");expect(()=>readFileSync(join(target,"old.txt"))).toThrow();
}));

test("equal and ancestor targets are refused before source removal",scratch(async root=>{
 const source=join(root,"parent","source"),child=join(source,"child"),alias=join(root,"alias");mkdirSync(child,{recursive:true});write(source,"keep.txt","safe");symlinkSync(source,alias,"junction");
 for(const target of [source,dirname(source),child,join(source,"missing","child"),alias]){
  await expect(snapshotCloneTreeV1(source,target,undefined,{platform:"win32"})).rejects.toThrow();
  expect(readFileSync(join(source,"keep.txt"),"utf8")).toBe("safe");
 }
}));

test("missing source cannot remove an existing destination",scratch(async root=>{
 for(const platform of ["win32","linux","darwin"]){
  const target=join(root,`target-${platform}`);mkdirSync(target);write(target,"keep.txt","safe");
  await expect(snapshotCloneTreeV1(join(root,"missing"),target,undefined,{platform})).rejects.toThrow();
  expect(readFileSync(join(target,"keep.txt"),"utf8")).toBe("safe");
 }
}));

test("baseline clone refuses a missing or overlapping source without deleting data",scratch(async root=>{
 const source=join(root,"parent","source"),target=join(root,"target");mkdirSync(source,{recursive:true});mkdirSync(target);
 write(source,"keep.txt","source");write(target,"keep.txt","target");
 await expect(landCloneTreeV1(join(root,"missing"),target,undefined,"win32")).rejects.toThrow();
 expect(readFileSync(join(target,"keep.txt"),"utf8")).toBe("target");
 for(const destination of [source,dirname(source),join(source,"new","target")]){
  await expect(landCloneTreeV1(source,destination,undefined,"win32")).rejects.toThrow();
  expect(readFileSync(join(source,"keep.txt"),"utf8")).toBe("source");
 }
}));

test("baseline clone preserves a dangling symbolic leaf",scratch(async root=>{
 const source=join(root,"source"),baseline=join(root,"baseline"),target=join(root,"target");
 try{symlinkSync(vectors.danglingLinkTarget,source,"file");}catch(error){if((error as NodeJS.ErrnoException).code==="EPERM")return;throw error;}
 await cp(source,baseline,{verbatimSymlinks:true});
 expect(readlinkSync(baseline)).toBe(vectors.danglingLinkTarget);
 await landCloneTreeV1(source,target,undefined,"win32");
 const ref=Bun.spawnSync([requireTestToolV1("python"),"-c","import json,os,sys; print(json.dumps(os.readlink(sys.argv[1])))",target]);
 expect(ref.exitCode).toBe(0);
 expect(JSON.parse(ref.stdout.toString())).toBe(vectors.danglingLinkTarget);
 expect(()=>statSync(target)).toThrow();
}));

test("physical Windows copies stop before abort returns",scratch(async root=>{
 const source=join(root,"source"),target=join(root,"target");mkdirSync(source);for(let i=0;i<8;i++)write(source,`${i}.txt`,"content");
 const abort=new AbortController(),reason=Error("cancel physical"),held:Array<()=>void>=[];let active=0;
 const pending=snapshotCloneTreeV1(source,target,abort.signal,{platform:"win32",copy:async(from,to,options)=>{active++;try{await cp(from,to,{...options,filter:async(...args)=>{await new Promise<void>(resolve=>held.push(resolve));return options?.filter?options.filter(...args):true;}});}finally{active--;}}});
 while(held.length<4)await new Promise<void>(resolve=>setTimeout(resolve,5));abort.abort(reason);for(const release of held)release();await expect(pending).rejects.toBe(reason);expect(active).toBe(0);
}));

test("failure waits for every started copy and never starts another",scratch(async root=>{
 const source=join(root,"source"),target=join(root,"target");mkdirSync(source);for(let i=0;i<8;i++)write(source,`${i}.txt`,"x");
 let active=0,started=0,release!:()=>void;const held=new Promise<void>(resolve=>{release=resolve;}),failure=Error("copy failed");
 const pending=snapshotCloneTreeV1(source,target,undefined,{platform:"win32",copy:async()=>{const index=started++;active++;try{if(index===0){await Promise.resolve();throw failure;}await held;}finally{active--;}}});
 await new Promise<void>(resolve=>setTimeout(resolve,30));expect(started).toBe(vectors.parallelism);let settled=false;void pending.catch(()=>{settled=true;});await Promise.resolve();expect(settled).toBe(false);release();await expect(pending).rejects.toBe(failure);expect(active).toBe(0);expect(started).toBe(vectors.parallelism);
}));

test("cancellation waits for started copies before returning",scratch(async root=>{
 const source=join(root,"source"),target=join(root,"target");mkdirSync(source);for(let i=0;i<8;i++)write(source,`${i}.txt`,"x");
 const abort=new AbortController(),reason=Error("cancel"),held:Array<()=>void>=[];let active=0,started=0;
 const pending=snapshotCloneTreeV1(source,target,abort.signal,{platform:"win32",copy:async()=>{started++;active++;try{await new Promise<void>(resolve=>held.push(resolve));}finally{active--;}}});
 await new Promise<void>(resolve=>setTimeout(resolve,30));abort.abort(reason);let settled=false;void pending.catch(()=>{settled=true;});await Promise.resolve();expect(settled).toBe(false);for(const release of held)release();await expect(pending).rejects.toBe(reason);expect(active).toBe(0);expect(started).toBe(vectors.parallelism);
}));

test("on APFS a whole directory is cloned with one clonefile call: same tree, atomic (an existing target is never touched), the port decides, and a refusal falls back to the entry-wise clone",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-dirclone-"));
 try{
  const source=join(root,"source");mkdirSync(join(source,"a/b"),{recursive:true});writeFileSync(join(source,"a/b/f.txt"),"one");writeFileSync(join(source,"g.txt"),"two");symlinkSync("g.txt",join(source,"link"));
  if(process.platform==="darwin"){
   const target=join(root,"native");expect(await snapshotCloneDirectoryNativeV1(source,target)).toBe(true);
   expect(readFileSync(join(target,"a/b/f.txt"),"utf8")).toBe("one");expect(readlinkSync(join(target,"link"))).toBe("g.txt");
   expect(await snapshotCloneDirectoryNativeV1(source,target),"an existing target is refused").toBe(false);
  }else expect(await snapshotCloneDirectoryNativeV1(source,join(root,"native"))).toBe(false);
  let asked=0;const viaPort=join(root,"port");
  await snapshotCloneTreeV1(source,viaPort,undefined,{platform:"darwin",directoryClone:async(from,to)=>{asked++;cpSync(from,to,{recursive:true,verbatimSymlinks:true});return true;}});
  expect(asked).toBe(1);expect(readFileSync(join(viaPort,"g.txt"),"utf8")).toBe("two");
  const fallback=join(root,"fallback");
  await snapshotCloneTreeV1(source,fallback,undefined,{platform:process.platform==="darwin"?"darwin":"linux",directoryClone:async()=>false});
  expect(readFileSync(join(fallback,"a/b/f.txt"),"utf8")).toBe("one");
 }finally{rmSync(root,{recursive:true,force:true});}
});
