import {createHash,randomBytes} from "node:crypto";
import {chmodSync,mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir,userInfo} from "node:os";
import {join} from "node:path";
import sealed from "../../../../🏛️sealed/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";

const hash=bytes=>createHash("sha256").update(bytes).digest("hex"),holds=(file,digest)=>{try{return hash(readFileSync(file))===digest;}catch{return false;}};

/** 🚚️ Transports the exact immutable loader as a read-only content-addressed file named by its digest (`directory` defaults to a private per-user directory; a store passes its own), so the command line carries only the file path and the operands, whatever the loader size; a file that does not hash to its name is replaced atomically. */
export function capturedLoaderArgumentsV1(loader,args,directory=join(tmpdir(),"semio-captured-loaders-"+userInfo().uid)){
 const bytes=Buffer.from(loader,"utf8");
 if(!bytes.length||bytes.toString("utf8")!==loader)throw refuseBuildV1("invalid","source.utf-8-captured-loader-required");
 const digest=hash(bytes),file=join(directory,digest+".loader.js");
 if(!holds(file,digest)){
  mkdirSync(directory,{recursive:true,mode:0o700});
  const staged=join(directory,digest+"."+randomBytes(8).toString("hex")+".tmp");
  try{writeFileSync(staged,bytes,{flag:"wx",mode:0o444});if(process.platform!=="win32")chmodSync(staged,0o444);renameSync(staged,file);}
  catch(error){rmSync(staged,{force:true});if(!holds(file,digest))throw error;}
 }
 return [file,...args];
}

/** 🚚️ The program argument that starts an immutable loader file (its operands follow it). */
export const capturedLoaderPrefixV1=(loader,directory)=>capturedLoaderArgumentsV1(loader,[],directory);

/** 📏️ Bounds the quoted CreateProcess command line conservatively using UTF-16 code units. */
export function capturedCommandLineFitsV1(command,args,maximum=sealed.maximumCommandLineCharacters){
 const quotedLength=value=>value.replace(/(\\*)"/gu,'$1$1\\"').replace(/(\\+)$/u,'$1$1').length+2;
 return [command,...args].reduce((length,value)=>length+quotedLength(value)+1,0)<=maximum;
}
