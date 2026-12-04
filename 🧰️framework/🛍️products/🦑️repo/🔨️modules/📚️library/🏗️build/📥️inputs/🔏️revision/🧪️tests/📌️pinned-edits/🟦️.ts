/** 📌️ Contract: a command that started on an immutable image of its implementation reads every admitted Source from that image, whatever is edited, removed or replaced in the live tree before, between or after its reads; no read throws a stale-implementation error, so nothing restarts (zero restarts, every answer names the pinned bytes). Verified against an independent Python oracle. */
import{expect,test}from"bun:test";
import{copyFileSync,mkdirSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{dirname,join,parse,relative as pathRelative,sep}from"node:path";
import{fileURLToPath,pathToFileURL}from"node:url";
import{createHash}from"node:crypto";
import{privateRepositoryWorkspaceV1}from"../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import{mirrorRevisionReaderDirectoryV1}from"../🪞️mirror/🟦️.ts";
import{staleImplementationOfV1}from"../../../../🧷️format-stamps/🟨️.mjs";
import fixture from"./🔣️.json";

type Read={sha256:string;byteLength:number;text:string|null};
const here=dirname(fileURLToPath(import.meta.url)),module=fileURLToPath(new URL("../../🟨️.mjs",import.meta.url)),physicalRoot=parse(module).root;
const sha=(text:string)=>createHash("sha256").update(text).digest("hex"),relative=(path:string)=>pathRelative(physicalRoot,path).split(sep).join("/");
const oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(here,"🐍️.py"),join(here,"🔣️.json")]).stdout.toString()) as Record<string,{restarts:number;reads:Read[]}>;

test("the oracle answers every scenario",()=>{expect(Object.keys(oracle).sort()).toEqual(fixture.scenarios.map(row=>row.id).sort());});

for(const scenario of fixture.scenarios)test("pinned image: "+scenario.id,async()=>{
 const root=await(await privateRepositoryWorkspaceV1()).scratch("pinned-edits-"),files=Object.entries(fixture.files),own=[module,fileURLToPath(new URL("../../🧬️schema/🔣️.json",import.meta.url))].map(path=>({path:relative(path),sha256:sha(readFileSync(path,"utf8"))}));
 for(const[name,text]of files){mkdirSync(dirname(join(root,name)),{recursive:true});writeFileSync(join(root,name),text);}
 const sources=[...own,...files.map(([name,text])=>({path:relative(join(root,name)),sha256:sha(text)}))].sort((a,b)=>Buffer.compare(Buffer.from(a.path),Buffer.from(b.path)));
 const pinned=new Map<string,Buffer>([...own.map(row=>[join(physicalRoot,row.path),readFileSync(join(physicalRoot,row.path))] as[string,Buffer]),...files.map(([name,text])=>[join(root,name),Buffer.from(text)] as[string,Buffer])]),key="__pinnedReaderV1"+Math.random().toString(16).slice(2);
 (globalThis as Record<string,unknown>)[key]=(path:string)=>pinned.get(path);
 const file=join(mirrorRevisionReaderDirectoryV1(root),"🟨️.mjs");
 writeFileSync(file,new Bun.Transpiler({loader:"js",define:{"import.meta.semioPhysicalSourceURL":JSON.stringify(pathToFileURL(module).href),"import.meta.semioCapturedPhysicalSources":JSON.stringify({version:1,root:physicalRoot,sources}),"import.meta.semioCapturedPhysicalSourceImages":"undefined","import.meta.semioCapturedPhysicalSourceReader":"globalThis."+key}}).transformSync(readFileSync(module,"utf8").replace("from\"./","from\""+pathToFileURL(join(module,"..")).href+"/")));
 const loaded=await import(pathToFileURL(file).href+"?"+Math.random()),reads:Read[]=[];let restarts=0;
 try{
  for(const step of scenario.steps as Record<string,unknown>[]){
   const path=join(root,String(step.edit??step.remove??step.read));
   if("edit"in step)writeFileSync(path,String(step.to));
   else if("remove"in step)rmSync(path);
   else try{reads.push(loaded.captureBoundedSourceRevisionV1(path,65536,step.text===true));}catch(error){if(staleImplementationOfV1(error))restarts++;throw error;}
  }
  expect({restarts,reads}).toEqual(oracle[scenario.id]);
 }finally{delete(globalThis as Record<string,unknown>)[key];rmSync(root,{recursive:true,force:true});}
});
