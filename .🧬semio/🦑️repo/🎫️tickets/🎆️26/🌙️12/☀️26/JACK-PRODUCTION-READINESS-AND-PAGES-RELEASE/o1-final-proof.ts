import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,readdir} from "node:fs/promises";
import {join,relative,sep} from "node:path";

type Row=Readonly<{path:string;sha:string}>;
const digest=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");
const stageDigest="08d8721b7555d98b18dc6d58469291ae5ee115f2500379f00913c83229ced2d0";

/** 🔎️ Checks every final file and deletion independently of the stage assembler. */
export async function proveFinalRowsV1(rows:readonly Row[],deletes:readonly string[],read:(path:string)=>Promise<string|null>){
 const names=new Set<string>();
 for(const row of rows){assert(!names.has(row.path),row.path);names.add(row.path);assert.equal(await read(row.path),row.sha,row.path)}
 for(const path of deletes){assert(!names.has(path),path);names.add(path);assert.equal(await read(path),null,path)}
 return names.size;
}

/** 🗂️ Reads the exact frozen publication, transport and peer rows from their pinned inventories. */
export async function readJackPublicationRowsV1(generated:string){
 const stage=JSON.parse((await checked(join(generated,"nz","stage.json"),stageDigest)).toString());
 assert.equal(stage.id,"nz");
 const deletes:readonly string[]=stage.deletes;
 assert.equal(deletes.length,6);
 const files=await inventory("nz","dc67e52f81bab1fc67cf2f76aeaa4c5afb4829f9e2ce5ed1ced6e9c6c0ee76f4");
 assert.equal(files.length,100);
 const mp=await inventory("mp","91439b6b2d7514142548f8ea385e95be05c5a7872d600bbdbd661346f96672c4");
 const r=await inventory("r","3b6f673c0b6a89e0ad2851e62a3266a3949ed04fa8514bf4b3b6390914bb4fda");
 const receipt=JSON.parse((await checked(join(generated,"mv-receipt.json"),"48bff8c5962d93fd4ef206e344099b2783246fbc99e4465c44948f60d6e7a4c9")).toString());
 const peers=Object.entries<string>(receipt.omittedLive).map(([path,sha])=>({path,sha}));
 return {files,deletes,transport:[...mp,...r],r,peers};

 async function inventory(id:string,pin:string){
  const dir=join(generated,id,"tree"),rows:Row[]=[];
  for(const entry of await readdir(dir,{recursive:true,withFileTypes:true})){
   if(entry.isDirectory())continue;
   assert(entry.isFile());
   const file=join(entry.parentPath,entry.name);
   rows.push({path:relative(dir,file).split(sep).join("/"),sha:digest(await readFile(file))});
  }
  rows.sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
  assert.equal(digest(JSON.stringify(rows.map(row=>[row.path,row.sha]))),pin,id);
  return rows;
 }
}

async function checked(path:string,pin:string){
 const bytes=await readFile(path);
 assert.equal(digest(bytes),pin,path);
 return bytes;
}

/** 📏️ Reads one physical publication file or positively observes its absence. */
export async function publicationPhysicalHashV1(root:string,path:string){
 try{
  const file=join(root,path),info=await lstat(file);
  assert(info.isFile()&&!info.isSymbolicLink(),path);
  return digest(await readFile(file));
 }catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e}
}

/** 🧾️ Proves the complete frozen publication target and retained transport/peer files. */
export async function proveJackPublicationFinalV1(root:string,generated:string,verifyCaptured?:(files:readonly Row[])=>Promise<void>){
 const {files,deletes,transport,peers}=await readJackPublicationRowsV1(generated);
 const all=[...files,...transport,...peers];
 await proveFinalRowsV1(all,deletes,path=>publicationPhysicalHashV1(root,path));
 await verifyCaptured?.(all);
 await checked(join(generated,"nz","stage.json"),stageDigest);
 return {files:files.length,deletes:deletes.length,transport:transport.length,peers:peers.length};
}
