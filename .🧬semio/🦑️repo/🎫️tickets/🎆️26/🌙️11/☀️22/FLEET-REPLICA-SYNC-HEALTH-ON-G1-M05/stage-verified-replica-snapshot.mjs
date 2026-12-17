import {createHash} from "node:crypto";
import {mkdir,readFile,rename,symlink,writeFile} from "node:fs/promises";
import {dirname,join,resolve,sep} from "node:path";

const [store,worktree,digest]=process.argv.slice(2);
if(!/^[a-f0-9]{64}$/.test(digest))throw Error("Invalid fleet seal digest");
const offer=join(store,"v1","bootstrap","code",digest);
const sealText=await readFile(join(offer,"sealed.json"),"utf8");
const seal=JSON.parse(sealText);
if(seal.version!==1||seal.digest!==digest||!seal.files?.length)throw Error("Invalid fleet seal");
const fallback=join(worktree,".cache","f","code",digest);
const files=join(worktree,".cache","f","boot-code",digest.slice(0,12));
const cp1252=new TextDecoder("windows-1252");
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
async function matching(path,row){
 try{
  const bytes=await readFile(path);
  return bytes.length===row.bytes&&hash(bytes)===row.sha256?bytes:null;
 }catch(error){
  if(error.code==="ENOENT"||error.code==="ENOTDIR")return null;
  throw error;
 }
}
let next=0,local=0,nfs=0,blob=0;
await Promise.all(Array.from({length:16},async()=>{
 while(next<seal.files.length){
  const row=seal.files[next++];
  if(!/^[a-f0-9]{64}$/.test(row.sha256)||row.path.split("/").some(part=>!part||part==="."||part===".."||part.includes("\\")||part.includes(":")))throw Error("Invalid file entry");
  const target=resolve(files,row.path);
  if(!target.startsWith(files+sep)||target.length>256)throw Error("Snapshot destination outside path budget: "+row.path);
  let bytes=await matching(join(worktree,row.path),row);
  if(bytes)local++;
  else{
   const windowsPath=row.path.split("/").map(part=>cp1252.decode(Buffer.from(part,"utf8"))).join(sep);
   bytes=await matching(join(store,"v1","blobs",row.sha256.slice(0,2),row.sha256),row);
   if(bytes)blob++;
   else{
    bytes=await matching(join(offer,"files",windowsPath),row);
    if(bytes)nfs++;
   }
  }
  if(!bytes)throw Error("No verified copy of "+row.path);
  await mkdir(dirname(target),{recursive:true});
  await writeFile(target,bytes);
 }
}));
await mkdir(fallback);
await symlink(files,join(fallback,"files"),"junction");
const sealPath=join(fallback,"sealed.json");
await writeFile(sealPath+".tmp",sealText,{flag:"wx"});
await rename(sealPath+".tmp",sealPath);
console.log(JSON.stringify({digest,files:seal.files.length,local,nfs,blob,fallback}));