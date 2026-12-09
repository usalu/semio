/** ⏱️ Measures the cost of making replica applies durable on many small files: plain copy+rename (today), fsync before rename, fsync before rename plus a per-round barrier (directory fsync on POSIX, target fsync on Windows), and the rehash that a crash recovery would pay instead. Usage: bun fsync-bench.ts <scratch-directory> [files] [bytes] */
import {createHash,randomBytes} from "node:crypto";
import {mkdirSync,rmSync,writeFileSync} from "node:fs";
import {open,readFile,rename} from "node:fs/promises";
import {join} from "node:path";

const [root="bench",count="2000",size="1500"]=process.argv.slice(2),files=Number(count),bytes=Number(size);
rmSync(root,{recursive:true,force:true});
const blobs=join(root,"blobs");mkdirSync(blobs,{recursive:true});
for(let index=0;index<files;index++)writeFileSync(join(blobs,String(index)),randomBytes(bytes));
const syncHandle=async(path:string,flags:string):Promise<void>=>{try{const handle=await open(path,flags);try{await handle.sync();}finally{await handle.close();}}catch{}};
async function variant(name:string,fsyncFile:boolean,barrier:boolean):Promise<void>{
 const tree=join(root,name),tmp=join(root,`${name}-tmp`);
 for(let directory=0;directory<files/20;directory++)mkdirSync(join(tree,String(directory)),{recursive:true});
 mkdirSync(tmp,{recursive:true});
 const started=performance.now(),touched=new Set<string>(),targets:string[]=[];
 for(let index=0;index<files;index++){
  const data=await readFile(join(blobs,String(index))),staged=join(tmp,String(index)),directory=join(tree,String(Math.floor(index/20))),target=join(directory,String(index));
  const handle=await open(staged,"wx");
  try{await handle.writeFile(data);if(fsyncFile)await handle.sync();}finally{await handle.close();}
  await rename(staged,target);touched.add(directory);targets.push(target);
 }
 const applied=performance.now();
 if(barrier){
  if(process.platform==="win32")await Promise.all(targets.map(target=>syncHandle(target,"r+")));
  else for(const directory of touched)await syncHandle(directory,"r");
 }
 const done=performance.now();
 console.log(JSON.stringify({variant:name,files,bytes,applyMs:Math.round(applied-started),barrierMs:Math.round(done-applied),perFileMs:Number(((done-started)/files).toFixed(3))}));
}
async function concurrent(name:string,width:number):Promise<void>{
 const tree=join(root,name),tmp=join(root,`${name}-tmp`);
 for(let directory=0;directory<files/20;directory++)mkdirSync(join(tree,String(directory)),{recursive:true});
 mkdirSync(tmp,{recursive:true});
 const started=performance.now(),touched=new Set<string>(),targets:string[]=[];
 let next=0;
 const lane=async():Promise<void>=>{
  for(let index=next++;index<files;index=next++){
   const data=await readFile(join(blobs,String(index))),staged=join(tmp,String(index)),directory=join(tree,String(Math.floor(index/20))),target=join(directory,String(index));
   const handle=await open(staged,"wx");
   try{await handle.writeFile(data);await handle.sync();}finally{await handle.close();}
   await rename(staged,target);touched.add(directory);targets.push(target);
  }
 };
 await Promise.all(Array.from({length:width},lane));
 const applied=performance.now();
 if(process.platform==="win32")await Promise.all(targets.map(target=>syncHandle(target,"r+")));
 else for(const directory of touched)await syncHandle(directory,"r");
 const done=performance.now();
 console.log(JSON.stringify({variant:name,width,files,bytes,applyMs:Math.round(applied-started),barrierMs:Math.round(done-applied),perFileMs:Number(((done-started)/files).toFixed(3))}));
}
async function rehash():Promise<void>{
 const tree=join(root,"plain"),started=performance.now();
 for(let index=0;index<files;index++)createHash("sha256").update(await readFile(join(tree,String(Math.floor(index/20)),String(index)))).digest("hex");
 console.log(JSON.stringify({variant:"rehash-after-crash",files,bytes,ms:Math.round(performance.now()-started)}));
}
await variant("plain",false,false);
await variant("fsync",true,false);
await variant("fsync-barrier",true,true);
await concurrent("fsync-lanes-8",8);
await concurrent("fsync-lanes-32",32);
await rehash();
rmSync(root,{recursive:true,force:true});
