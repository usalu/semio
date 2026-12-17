import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtemp,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {checkoutSnapshotProtocolV1,visitCheckoutSnapshotRowLinesV1} from "../🟦️.ts";

test("row visitor hashes exact streamed bytes, honors bounds and cancels",async()=>{
 const root=await mkdtemp(join(tmpdir(),"semio-checkout-rows-")),bytes=Buffer.from("f\t"+"a".repeat(65529)+"🌍️\tvalue\n"+"l\tlink\ttarget\n"),path=join(root,checkoutSnapshotProtocolV1().rowsName),lines:string[]=[];
 try{
  await writeFile(path,bytes);const result=await visitCheckoutSnapshotRowLinesV1(root,bytes.length,new AbortController().signal,line=>{lines.push(line);});
  expect(result).toEqual({bytes:bytes.length,digest:createHash("sha256").update(bytes).digest("hex")});expect(lines).toEqual(bytes.toString("utf8").trimEnd().split("\n"));
  await expect(visitCheckoutSnapshotRowLinesV1(root,bytes.length-1,new AbortController().signal,()=>{})).rejects.toThrow();
  await expect(visitCheckoutSnapshotRowLinesV1(root,-1,new AbortController().signal,()=>{})).rejects.toThrow();
  const abort=new AbortController();await expect(visitCheckoutSnapshotRowLinesV1(root,bytes.length,abort.signal,()=>{abort.abort();})).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true});}
});
