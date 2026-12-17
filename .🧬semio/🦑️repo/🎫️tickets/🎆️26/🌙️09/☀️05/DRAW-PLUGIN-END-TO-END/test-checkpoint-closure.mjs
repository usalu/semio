import {blake3} from "@noble/hashes/blake3.js";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const root=dirname(fileURLToPath(import.meta.url));const f=await Bun.file(join(root,"checkpoint-closure-fixture.json")).json();
function page(i,body,next){let p=new Uint8Array(56+body.length),v=new DataView(p.buffer);p.set(new TextEncoder().encode(f.magic));v.setUint32(4,i);v.setUint32(8,2);v.setBigUint64(12,BigInt(f.size));v.setUint32(20,body.length);p.set(next,24);p.set(body,56);return p}
const last=page(1,new Uint8Array([f.lastByte]),new Uint8Array(32));const first=page(0,new Uint8Array(f.pageBytes).fill(f.firstByte),blake3(last));
const child=Bun.spawn(["repo","tools","exec","--light","python","--",join(root,"test-checkpoint-closure.py")],{env:{...process.env,CHECKPOINT_CLOSURE_ROOT:Buffer.from(blake3(first)).toString("hex")},stdout:"inherit",stderr:"inherit"});process.exit(await child.exited);
