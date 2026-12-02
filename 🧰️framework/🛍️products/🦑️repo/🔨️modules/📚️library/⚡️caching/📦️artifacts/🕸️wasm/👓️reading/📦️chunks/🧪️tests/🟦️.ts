import {test,expect} from "bun:test";
import Ajv from "ajv";
import {sha256} from "@noble/hashes/sha2.js";
import {bytesToHex} from "@noble/hashes/utils.js";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {prepareCheckedChunksV1,withCheckedFileV1} from "../🟦️.ts";
import {mkdtemp,writeFile,rm,open} from "node:fs/promises";
import {join,resolve} from "node:path";

test("checked chunks match independent SHA-256 and reject changed bytes before delivery",async()=>{
 let bytes=Buffer.concat([Buffer.alloc(1048576,37),Buffer.from(fixture.tail)]);const original=Buffer.from(bytes),read=async(offset:number,target:Uint8Array)=>{const count=Math.min(target.length,Math.max(0,bytes.length-offset));target.set(bytes.subarray(offset,offset+count));return count;},signal=new AbortController().signal,digest=bytesToHex(sha256(original)),input={version:1 as const,bytes:original.length,sha256:digest};expect(new Ajv({strict:false}).compile(schema)(input)).toBe(true);
 const checked=await prepareCheckedChunksV1(input,read,signal);const delivered:Uint8Array[]=[];for await(const chunk of checked.read(read,signal))delivered.push(chunk);expect(Buffer.concat(delivered)).toEqual(original);
 const iterator=checked.read(read,signal)[Symbol.asyncIterator]();expect((await iterator.next()).value).toEqual(original.subarray(0,1048576));bytes[1048576]^=1;await expect(iterator.next()).rejects.toThrow("changed");bytes=original.subarray(0,original.length-1);await expect(async()=>{for await(const _ of checked.read(read,signal)){};}).toThrow("short");
 const abort=new AbortController();abort.abort(Error("cancelled"));await expect(prepareCheckedChunksV1(input,read,abort.signal)).rejects.toThrow("cancelled");bytes=original;await expect(prepareCheckedChunksV1({...input,sha256:"0".repeat(64)},read,signal)).rejects.toThrow("digest");await expect(prepareCheckedChunksV1({...input,bytes:8589934593},read,signal)).rejects.toThrow();bytes=Buffer.concat([original,Buffer.from("x")]);await expect(prepareCheckedChunksV1(input,read,signal)).rejects.toThrow("extra");
 bytes=original;const partial=async(offset:number,target:Uint8Array)=>read(offset,target.subarray(0,Math.min(target.length,65536))),partialChecked=await prepareCheckedChunksV1(input,partial,signal);const controller=new AbortController(),cancelled=partialChecked.read(partial,controller.signal)[Symbol.asyncIterator]();expect((await cancelled.next()).done).toBe(false);controller.abort(Error("stream cancelled"));await expect(cancelled.next()).rejects.toThrow("stream cancelled");
});

test("checked descriptor reopens the original file and refuses a changed later chunk",async()=>{
 const root=await mkdtemp(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated/chunks-")),path=join(root,"payload"),bytes=Buffer.concat([Buffer.alloc(1048576,42),Buffer.from(fixture.tail)]);await writeFile(path,bytes);const signal=new AbortController().signal,digest=bytesToHex(sha256(bytes));
 try{await expect(withCheckedFileV1(path,digest,signal,()=>{},async file=>{expect(file.bytes).toBe(bytes.length);let seen=0;await expect(file.read(signal,async chunk=>{seen+=chunk.length;if(seen===1048576){const writable=await open(path,"r+");try{await writable.write(Buffer.from("!"),0,1,1048576);}finally{await writable.close();}}})).rejects.toThrow("changed");expect(seen).toBe(1048576);})).rejects.toThrow("changed");}finally{await rm(root,{recursive:true,force:true});}
});
