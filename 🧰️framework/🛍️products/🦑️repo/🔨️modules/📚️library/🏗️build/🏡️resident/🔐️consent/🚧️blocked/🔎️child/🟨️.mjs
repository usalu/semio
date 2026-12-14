/** 🔎️ The probe child of the consent door: `<this file> <checkout>` announces each step over its channel (`{at}`), reads the first bytes of one file of the checkout and writes a marker below `.cache`, and ends with `{done,read,write}` naming `ok` or the error code of each call. A consent dialog parks the call and nothing answers, which the parent judges by its bound.
 * @see ../🧬️schema/🔣️.json (`ChildMessage`)
 * @see https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.files.user-selected.read-write */
import {closeSync,mkdirSync,openSync,readSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,root=process.argv[2],code=error=>typeof error?.code==="string"?error.code:"ERROR";
const send=message=>new Promise(done=>{if(typeof process.send==="function")process.send(message,done);else done();});

if(typeof root!=="string"||root.length===0){process.stderr.write("usage: child <checkout> / Aufruf: child <Checkout>\n");process.exit(2);}

const outcome={done:true,read:"ok",write:"ok"};
await send({at:"read"});
try{
 const descriptor=openSync(join(root,policy.readFile),"r");
 try{readSync(descriptor,Buffer.alloc(policy.readBytes),0,policy.readBytes,0);}finally{closeSync(descriptor);}
}catch(error){outcome.read=code(error);}
await send({at:"write"});
try{
 const directory=join(root,policy.writeDirectory),marker=join(directory,policy.writeName+"."+process.pid);
 mkdirSync(directory,{recursive:true});
 writeFileSync(marker,"");
 rmSync(marker,{force:true});
}catch(error){outcome.write=code(error);}
await send(outcome);
process.exit(0);
