import {createHash, randomUUID} from "node:crypto";
import {link, mkdir, readFile, readdir, unlink, writeFile} from "node:fs/promises";
import {join} from "node:path";

const root=process.cwd();
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary";
const paths=["🟦️.ts","🔤️fold/📜️script.ts","🔤️fold/🦀️.rs","🔤️fold/🔣️.json","🧬️schema/🔣️.json"];
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const file=async (path:string)=>{try{const data=await readFile(path);return {sha256:sha(data),bytes:data.length};}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}};
const snapshots=[];
for(const name of await readdir(join(root,".cache/f/k"))){
 try{
  const dir=join(root,".cache/f/k",name);
  const sealed=JSON.parse(await readFile(join(dir,"sealed.json"),"utf8"));
  const rows=[];
  for(const path of paths){
   const rel=`${base}/${path}`,data=await file(join(dir,"files",rel));
   const entry=sealed.files.find((entry:{path:string})=>entry.path===rel);
   rows.push({path,data,manifest:entry?{sha256:entry.sha256,bytes:entry.bytes}:null});
  }
  if(rows[3]?.data)snapshots.push({name,digest:sealed.digest,createdMs:sealed.createdMs,rows});
 }catch(error){if(!["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
}
const live=await Promise.all(paths.map(async path=>({path,data:await file(join(root,base,path))})));
if(process.argv.includes("--restore")){
 const donor=snapshots.find(snapshot=>snapshot.name==="d80e7f2c57bd");
 if(!donor)throw Error("sealed donor missing");
 for(const index of [0,1,4]){
  const row=donor.rows[index],current=live[index];
  if(!row?.data||!row.manifest||row.data.sha256!==row.manifest.sha256||row.data.sha256!==current?.data?.sha256)throw Error(`donor or live companion differs: ${paths[index]}`);
 }
 const row=donor.rows[3];
 if(!row?.data||!row.manifest||row.data.sha256!==row.manifest.sha256||row.data.bytes!==row.manifest.bytes||row.data.sha256!=="9595f175dfc7ebd3bf4e47017c06d6ddb02a2446e2a09785f15b5751b0b7b029")throw Error("fold donor is not the sealed expected data");
 const data=await readFile(join(root,".cache/f/k",donor.name,"files",base,paths[3]!));
 if(sha(data)!==row.manifest.sha256)throw Error("donor changed");
 const generated=join(import.meta.dirname,"🗑️generated");
 await mkdir(generated,{recursive:true});
 const staged=join(generated,`boundary-fold-${randomUUID()}.json`);
 await writeFile(staged,data,{flag:"wx"});
 try{
  for(const index of [0,1,4])if((await file(join(root,base,paths[index]!)))?.sha256!==donor.rows[index]?.data?.sha256)throw Error(`live companion changed: ${paths[index]}`);
  await link(staged,join(root,base,paths[3]!));
 }finally{await unlink(staged);}
 console.log(JSON.stringify({restored:paths[3],sha256:sha(data)}));
}else{
 const peers=[];
 for(const name of await readdir("/Volumes/semio-store/v1/origins")){
  if(!name.startsWith("g1-"))continue;
  try{
   const dir=join("/Volumes/semio-store/v1/origins",name);
   const attest=JSON.parse(await readFile(join(dir,"attest.json"),"utf8"));
   const activity=JSON.parse(await readFile(join(dir,"activity.json"),"utf8").catch(()=>"{}"));
   const agents=JSON.parse(await readFile(join(dir,"agents/directory.json"),"utf8").catch(()=>"{}"));
   peers.push({name,wallMs:attest.wallMs,sync:attest.sync,stage:activity.stage,activityMs:activity.wallMs,agentsAtMs:agents.directory?.atMs,working:agents.directory?.sessions?.filter((session:{state:string})=>session.state==="working")});
  }catch(error){peers.push({name,error:(error as NodeJS.ErrnoException).code??String(error)});}
 }
 console.log(JSON.stringify(process.argv.includes("--peers")?{observedMs:Date.now(),peers}:{observedMs:Date.now(),live,snapshots,peers},null,2));
}
