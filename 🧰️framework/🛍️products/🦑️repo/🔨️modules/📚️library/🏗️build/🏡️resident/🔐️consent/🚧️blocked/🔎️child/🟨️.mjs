/** 🔎️ The probe child of the consent door: `process <this file> <checkout>` reads the first bytes of one file of the checkout and writes and removes a file below `.cache`, the two calls a build makes first; before each call it sends `{at}` so a call that never returns names its step, at the end it sends `{done,read,write}` with `ok` or the error code of each call. It runs as a forked, detached child of the door, the shape of the process that does the work, so what it is allowed to do is what the work is allowed to do. */
import {mkdir,open,rm} from "node:fs/promises";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,root=process.argv[2];
const send=message=>new Promise(done=>{if(process.send===undefined)done();else process.send(message,()=>done());});
const attempt=async work=>{try{await work();return"ok";}catch(error){return typeof error?.code==="string"?error.code:"EUNKNOWN";}};
if(typeof root==="string"&&root.length>0){
 await send({at:"read"});
 const read=await attempt(async()=>{const handle=await open(join(root,policy.readFile),"r");try{await handle.read(Buffer.alloc(policy.readBytes),0,policy.readBytes,0);}finally{await handle.close();}});
 await send({at:"write"});
 const write=await attempt(async()=>{
  const directory=join(root,policy.writeDirectory),file=join(directory,`${policy.writeName}-${process.pid}`);
  await mkdir(directory,{recursive:true});
  const handle=await open(file,"w");
  try{await handle.write("x");}finally{await handle.close();await rm(file,{force:true});}
 });
 await send({done:true,read,write});
 process.exit(0);
}
