import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,writeFile,rm} from "node:fs/promises";
import {join} from "node:path";
import {assertRasterCatalogCandidate} from "./raster-catalog-candidate.ts";

test("catalog candidate must match captured component and receipt",async()=>{
 const root=join(import.meta.dir,"🗑️generated");await mkdir(root,{recursive:true});
 const dir=await mkdtemp(join(root,"catalog-candidate-"));
 try{
  const candidate=join(dir,"semio_hub_raster_component.wasm"),staged=join(dir,"staged.wasm"),receiptPath=join(dir,"receipt.json"),capturePath=join(dir,"capture.json");
  const bytes=Buffer.from("candidate-test-component"),sha=(input:Buffer)=>createHash("sha256").update(input).digest("hex");
  await writeFile(candidate,bytes);await writeFile(staged,bytes);
  const receipt={strings:[candidate],units:[{message:{filenames:[candidate]},artifacts:[{path:0,sha256:sha(bytes)}]}]};
  const writeReceipt=async(value:unknown)=>{const encoded=Buffer.from(JSON.stringify(value));await writeFile(receiptPath,encoded);await writeFile(capturePath,JSON.stringify({exit:{status:0},receipt:{path:receiptPath,sha256:sha(encoded)}}));};
  await writeReceipt(receipt);
  expect(await assertRasterCatalogCandidate(capturePath,staged)).toEqual({sha256:sha(bytes),bytes:bytes.length});
  await writeFile(staged,Buffer.from("different-test-component"));await expect(assertRasterCatalogCandidate(capturePath,staged)).rejects.toThrow("differs");
  await writeFile(staged,bytes);await writeFile(candidate,Buffer.from("different-test-component"));await expect(assertRasterCatalogCandidate(capturePath,staged)).rejects.toThrow("captured compiler artifact");
  await writeFile(candidate,bytes);await writeReceipt({...receipt,units:[...receipt.units,...receipt.units]});await expect(assertRasterCatalogCandidate(capturePath,staged)).rejects.toThrow("exactly one");
  await writeReceipt(receipt);await writeFile(receiptPath,"tampered");await expect(assertRasterCatalogCandidate(capturePath,staged)).rejects.toThrow("receipt digest");
 }finally{await rm(dir,{recursive:true,force:true});}
});
