import{test,expect}from"bun:test";
import{mkdtempSync,mkdirSync,writeFileSync,existsSync,rmSync,readdirSync,readFileSync,chmodSync,lstatSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{errorTextV1}from"../../../../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import{removeEmptyNativeReceiverShellV1 as removeShell,quarantineStrandedNativeRootEntriesV1 as quarantineRoot}from"../🟦️.ts";
import type{PartitionMovePortsV1}from"../../../../../../../🔒️leases/🚚️moves/🟦️.ts";
import type{PartitionUseV1}from"../../../../../../../🔒️leases/🔎️holders/🟨️.mjs";
import{spawnSync}from"node:child_process";
import guard from"./🛡️guard.json";
import ages from"./🕰️ages.json";
import{systemPartitionPortsV1}from"../../../../../../../🔒️leases/🔎️holders/🟨️.mjs";
import{systemPartitionMovePortsV1}from"../../../../../../../🔒️leases/🚚️moves/🟦️.ts";
import{realpathSync,utimesSync}from"node:fs";
const free:PartitionMovePortsV1={use:()=>({state:"free"}),now:()=>0,say:()=>{}};
const removeEmptyNativeReceiverShellV1=(directory:string,root:string)=>removeShell(directory,root,undefined,free),quarantineStrandedNativeRootEntriesV1=(root:string,stamp:number)=>quarantineRoot(root,undefined,stamp,free);
const noted=(folder:string):unknown=>existsSync(folder+".origin.json")?JSON.parse(readFileSync(folder+".origin.json","utf8")):undefined;
const make=()=>mkdtempSync(join(tmpdir(),"receiver-shell-")),refusal=(run:()=>void):string=>{try{run();}catch(error){return errorTextV1(error,"en");}throw Error("Refusal required");};
test("empty receiver shell with or without empty mount directory is removed",()=>{const a=make(),b=make();mkdirSync(join(b,"m"));removeEmptyNativeReceiverShellV1(a,join(a,"m"));removeEmptyNativeReceiverShellV1(b,join(b,"m"));expect(existsSync(a)||existsSync(b)).toBe(false);});
test("a never published shell whose mount directory holds only empty directories (the lease directory of an image that was not born yet) is removed without asking",()=>{const a=make();mkdirSync(join(a,"m","data"),{recursive:true});mkdirSync(join(a,"m","vite","deps"),{recursive:true});removeEmptyNativeReceiverShellV1(a,join(a,"m"));expect(existsSync(a)).toBe(false);});
test("a never published shell whose mount directory holds files written while no image existed heals itself: the content moves to a sibling quarantine that the shell removal does not delete, and the shell is removed so the image can be born",()=>{const a=make();mkdirSync(join(a,"m","vite","deps"),{recursive:true});writeFileSync(join(a,"m","vite","deps","x.js"),"kept");writeFileSync(join(a,"m","profile-guard.json"),"{}");const quarantine=removeEmptyNativeReceiverShellV1(a,join(a,"m"));expect(quarantine).toBeDefined();expect(existsSync(a)).toBe(false);expect(readFileSync(join(quarantine!,"m","vite","deps","x.js"),"utf8")).toBe("kept");expect(readFileSync(join(quarantine!,"m","profile-guard.json"),"utf8")).toBe("{}");expect(dirname(quarantine!)).toBe(dirname(a));expect(quarantine).toMatch(/-stranded-/);rmSync(quarantine!,{recursive:true});});
test("a symbolic link or a published image below the shell is never removed",()=>{const a=make();mkdirSync(join(a,"m"));require("node:fs").symlinkSync(a,join(a,"m","link"));expect(refusal(()=>removeEmptyNativeReceiverShellV1(a,join(a,"m")))).toMatch(/manually/);expect(existsSync(join(a,"m","link"))).toBe(true);rmSync(join(a,"m","link"));rmSync(a,{recursive:true});});
test("receiver shell with stray sibling files is refused",()=>{const a=make();writeFileSync(join(a,"fixed.dir.partial"),"x");expect(()=>removeEmptyNativeReceiverShellV1(a,join(a,"m"))).toThrow(/fixed\.dir\.partial/);expect(existsSync(join(a,"fixed.dir.partial"))).toBe(true);rmSync(a,{recursive:true});});
test("stranded entries of an unmounted root are moved to a sibling quarantine and the root ends empty",()=>{const a=make(),root=join(a,"m");mkdirSync(join(root,"inference","selections"),{recursive:true});writeFileSync(join(root,"inference","selections","x"),"kept");const moved=quarantineStrandedNativeRootEntriesV1(root,7);expect(moved).toBe(join(a,"m-stranded-7"));expect(readdirSync(root)).toEqual([]);expect(readFileSync(join(moved!,"inference","selections","x"),"utf8")).toBe("kept");expect(quarantineStrandedNativeRootEntriesV1(root,8)).toBeUndefined();expect(existsSync(join(a,"m-stranded-8"))).toBe(false);rmSync(a,{recursive:true});});
test("stranded entries below a read-only unmounted root are quarantined too, and the root keeps its protective mode",()=>{const a=make(),root=join(a,"m");mkdirSync(join(root,"remote-execution"),{recursive:true});writeFileSync(join(root,"remote-execution","x"),"kept");chmodSync(root,0o555);try{const moved=quarantineStrandedNativeRootEntriesV1(root,9);expect(moved).toBe(join(a,"m-stranded-9"));expect(readdirSync(root)).toEqual([]);expect(lstatSync(root).mode&0o777).toBe(0o555);expect(readFileSync(join(moved!,"remote-execution","x"),"utf8")).toBe("kept");}finally{chmodSync(root,0o755);rmSync(a,{recursive:true});}});

test("every json case of the receiver shell lands in its outcome, checked against an independent recursive census",()=>{const{cases}=JSON.parse(readFileSync(join(__dirname,"🧱️shell-cases.json"),"utf8")) as{cases:{name:string,tree:Record<string,string|null>,outcome:string}[]};const census=(at:string):string[]=>readdirSync(at,{recursive:true,withFileTypes:true}).map(e=>`${join(e.parentPath,e.name).slice(at.length)}${e.isFile()?`=${readFileSync(join(e.parentPath,e.name),"utf8")}`:"/"}`).sort();for(const row of cases){const a=make();for(const[path,body]of Object.entries(row.tree)){if(body===null)mkdirSync(join(a,path),{recursive:true});else{mkdirSync(dirname(join(a,path)),{recursive:true});writeFileSync(join(a,path),body);}}const before=census(a);if(row.outcome==="refused"){expect(()=>removeEmptyNativeReceiverShellV1(a,join(a,"m")),row.name).toThrow();expect(census(a),row.name).toEqual(before);rmSync(a,{recursive:true});continue;}const moved=removeEmptyNativeReceiverShellV1(a,join(a,"m"));expect(existsSync(a),row.name).toBe(false);if(row.outcome==="removed"){expect(moved,row.name).toBeUndefined();continue;}expect(moved,row.name).toMatch(/-stranded-/);expect(census(moved!),row.name).toEqual(before);rmSync(moved!,{recursive:true});}});

test("a shell or a stranded root is moved or removed only while nobody works in the receiver, as an independent Python model decides",()=>{
 const results=guard.cases.map(row=>{
  const parent=make(),directory=join(parent,"r");
  try{
   mkdirSync(directory);
   for(const[path,body]of Object.entries(row.tree)){if(body===undefined)continue;mkdirSync(body===null?join(directory,path):dirname(join(directory,path)),{recursive:true});if(body!==null)writeFileSync(join(directory,path),body);}
   if(row.readOnly)chmodSync(join(directory,"m"),0o555);
   const census=(at:string):string[]=>(readdirSync(at,{recursive:true})as string[]).sort(),before=census(directory);
   const answers=[...row.answers]as PartitionUseV1[],asked:{own?:string;writesSinceMs?:number}[]=[],ports:PartitionMovePortsV1={use:request=>{asked.push(request);return answers.shift()!;},now:()=>0,say:()=>{}};
   let outcome="",refusal="";
   try{const moved=row.mover==="shell"?removeShell(directory,join(directory,"m"),"native-fixed-image:r",ports):quarantineRoot(join(directory,"m"),"native-fixed-image:r",7,ports);outcome=moved===undefined?"removed":"moved";const folder=moved;if(folder!==undefined)expect(noted(folder),row.name).toEqual({version:1,step:row.mover==="shell"?"removeEmptyNativeReceiverShellV1":"quarantineStrandedNativeRootEntriesV1",cause:"stray-write",atMs:0});else expect(readdirSync(parent),row.name).toEqual([]);}
   catch(error){refusal=(error as Error).message;outcome=asked.length===1?"stays":"returned";expect(census(directory),row.name).toEqual(before);expect(readdirSync(parent),row.name).toEqual(["r"]);}
   if(row.readOnly)expect(lstatSync(join(directory,"m")).mode&0o777,row.name).toBe(0o555);
   if(refusal)expect(refusal,row.name).toContain("partition-move.content-stays-");
   expect(asked.every(request=>request.own==="native-fixed-image:r"),row.name).toBe(true);
   return{outcome,quiet:asked[0]!.writesSinceMs===undefined};
  }finally{if(existsSync(join(directory,"m")))chmodSync(join(directory,"m"),0o755);rmSync(parent,{recursive:true,force:true});}
 });
 expect(results).toEqual(guard.cases.map(row=>({outcome:row.outcome,quiet:row.quiet})));
 const model=spawnSync("python3",["-I",join(__dirname,"🐍️.py")],{input:JSON.stringify(guard.cases),encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 expect(JSON.parse(model.stdout)).toEqual(results);
});

test("the age of the loose files decides, never that of an unattached image, and an image held open keeps everything in place",()=>{
 if(process.platform==="win32")return;
 for(const row of ages.cases){
  const parent=realpathSync(mkdtempSync(join(tmpdir(),"semio-ages-"))),directory=join(parent,"r");
  try{
   mkdirSync(join(directory,"m"),{recursive:true});
   for(const[path,age]of Object.entries(row.files as Record<string,string>)){const at=join(directory,path);writeFileSync(at,"x");if(age==="old"){const then=new Date(Date.now()-3_600_000);utimesSync(at,then,then);}}
   const open=row.held===null?[]:[{pid:16,command:"repo",fd:"3",path:join(directory,row.held)}],ports=systemPartitionMovePortsV1(undefined,{...systemPartitionPortsV1,platform:"darwin",open:()=>({rows:open})});
   const run=():string=>{return quarantineRoot(join(directory,"m"),undefined,7,ports)===undefined?"removed":"moved";};
   let outcome="stays";try{outcome=run();}catch(error){expect((error as Error).message,row.name).toContain("partition-move.content-stays-");}
   expect(outcome,row.name).toBe(row.outcome);
  }finally{rmSync(parent,{recursive:true,force:true});}
 }
});

test("a shell that holds the quarantine of its root and the note beside it is still moved aside whole",()=>{
 const a=make(),directory=join(a,"r");
 try{
  mkdirSync(join(directory,"m","x"),{recursive:true});writeFileSync(join(directory,"m","x","y"),"kept");
  const stranded=quarantineStrandedNativeRootEntriesV1(join(directory,"m"),7)!;
  const moved=removeEmptyNativeReceiverShellV1(directory,join(directory,"m"))!;
  expect(existsSync(directory)).toBe(false);
  expect(readFileSync(join(moved,"m-stranded-7","x","y"),"utf8")).toBe("kept");
  expect(existsSync(join(moved,"m-stranded-7.origin.json")),stranded).toBe(true);
 }finally{rmSync(a,{recursive:true,force:true});}
});
