import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdir,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {checkoutSnapshotProtocolV1,visitCheckoutSnapshotRowLinesV1} from "../🟦️.ts";
import fixture from "./row-visitor.json" with {type:"json"};

const ticket=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END");
test("streams bounded physical rows with async backpressure and stable digest",async()=>{
 const dir=join(ticket,"🗑️generated","row-visitor-"+process.pid),path=join(dir,checkoutSnapshotProtocolV1().rowsName),body="f\t"+"a".repeat(fixture.prefixUnits)+fixture.unicode+"\t"+"0".repeat(64)+"\t-\n"+"l\tlink\ttarget\n",bytes=Buffer.byteLength(body),lines:string[]=[];
 await mkdir(dir,{recursive:true});
 try{
  await writeFile(path,body);
  const result=await visitCheckoutSnapshotRowLinesV1(dir,bytes,new AbortController().signal,async line=>{await Promise.resolve();lines.push(line);});
  expect(result).toEqual({bytes,digest:fixture.digest});
  expect(createHash("sha256").update(body).digest("hex")).toBe(fixture.digest);
  expect(lines).toEqual(body.trimEnd().split("\n"));
  await expect(visitCheckoutSnapshotRowLinesV1(dir,bytes-1,new AbortController().signal,()=>{})).rejects.toThrow();
  await writeFile(path,"unterminated");
  await expect(visitCheckoutSnapshotRowLinesV1(dir,12,new AbortController().signal,()=>{})).rejects.toThrow();
  await writeFile(path,Buffer.from([0xff,0x0a]));
  await expect(visitCheckoutSnapshotRowLinesV1(dir,2,new AbortController().signal,()=>{})).rejects.toThrow();
  const controller=new AbortController();controller.abort();
  await expect(visitCheckoutSnapshotRowLinesV1(dir,2,controller.signal,()=>{})).rejects.toThrow();
 }finally{await rm(dir,{recursive:true,force:true});}
});
