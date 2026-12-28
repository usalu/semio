/** 🔏️ Seals binaries in a scratch store the way a publication does, without a native record: `<store> <binary> <source digest> …`. */
import {pathToFileURL} from "node:url";import {createHash} from "node:crypto";import {readFileSync,cpSync,mkdirSync,statSync} from "node:fs";import {join} from "node:path";
const [entry,store,...rest]=process.argv.slice(2);
if(store.startsWith("/Users/Shared"))throw Error("scratch only");
const {publishBootstrapV1}=await import(pathToFileURL(entry).href);
for(let i=0;i<rest.length;i+=2){const directory=join(store,"payload-"+i);mkdirSync(directory,{recursive:true});cpSync(rest[i],join(directory,"repo"));const sha256=createHash("sha256").update(readFileSync(rest[i])).digest("hex");
 console.log(sha256.slice(0,8),publishBootstrapV1(store,{version:1,target:"darwin-aarch64",sha256,bytes:statSync(rest[i]).size,sourceDigest:rest[i+1],generation:null,publishedAtMs:Date.now(),publisher:"g1-server",directory}));}
