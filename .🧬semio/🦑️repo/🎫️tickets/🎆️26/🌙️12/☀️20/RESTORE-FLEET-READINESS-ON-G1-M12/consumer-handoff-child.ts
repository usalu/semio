import {createHash} from "node:crypto";
import {fstatSync,readFileSync,readSync,realpathSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {scratchAcceptedStore} from "./accepted-reference-store.ts";
import {scratchFiveAuthority,readFiveOwnerToken} from "./peer-five-stage-authority.ts";
import {witnessedResume} from "./acceptance-witness.ts";

const root=resolve(process.argv[2]!),base=resolve(import.meta.dir,"🗑️generated");
if(dirname(root)!==base||!root.startsWith(join(base,"consumer-handoff-")))throw Error("scratch directory required");
let state:ReturnType<typeof scratchAcceptedStore>|undefined;
try{
 const input=JSON.parse(readFileSync(0,"utf8"));if(input.synthetic!==true||!/^case-[0-9]+\/pin\.json$/.test(input.pin))throw Error("synthetic input required");
 for(const path of [input.files.snapshot,input.files.store])if(!realpathSync(path).startsWith(base+"/"))throw Error("generated evidence required");
 state=scratchAcceptedStore(join(root,"state.sqlite"),false);
 const pin=()=>{try{return JSON.parse(readFileSync(join(root,input.pin),"utf8"));}catch{return undefined;}};
 const witness:Parameters<typeof witnessedResume>=[input.checkpointText,input.checkpointSignature,input.expect,state,input.witness,input.witnessSignature,pin,()=>input.now];
 const token=await scratchFiveAuthority(witness,input.policyText,input.policySignature,input.files,30000,new AbortController().signal,()=>input.now);
 if(!token)throw Error("witness or authority refused");
 const before=fstatSync(3,{bigint:true});if(!before.isFile()||before.size>1048576n)throw Error("bounded regular descriptor required");
 const hash=createHash("sha256"),buffer=Buffer.alloc(65536);let offset=0;
 while(offset<Number(before.size)){const n=readSync(3,buffer,0,Math.min(buffer.length,Number(before.size)-offset),offset);if(!n)throw Error("short descriptor");hash.update(buffer.subarray(0,n));offset+=n;}
 const after=fstatSync(3,{bigint:true}),digest=hash.digest("hex"),owner=readFiveOwnerToken(token);
 if(!owner||owner.binarySha256!==digest||before.dev!==after.dev||before.ino!==after.ino||before.size!==after.size||before.mtimeNs!==after.mtimeNs||before.ctimeNs!==after.ctimeNs)throw Error("descriptor or authority changed");
 console.log(JSON.stringify({accepted:true,digest,device:String(after.dev),inode:String(after.ino),synthetic:true}));
}catch{console.log(JSON.stringify({accepted:false,synthetic:true}));}finally{state?.close();}
