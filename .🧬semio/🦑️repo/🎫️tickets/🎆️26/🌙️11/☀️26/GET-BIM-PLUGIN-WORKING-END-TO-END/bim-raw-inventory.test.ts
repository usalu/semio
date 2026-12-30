import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir,mkdtemp,rm,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { verifyBimFileInventoryV1 } from "./pages-install.ts";
import vectors from "./bim-raw-inventory.vectors.json";

for(const row of vectors) test("raw product inventory "+row.name,async()=>{
  const generated=join(import.meta.dirname,"🗑️generated");
  await mkdir(generated,{recursive:true});
  const root=await mkdtemp(join(generated,"iv-"));
  const sha=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
  try {
    for(const [path,value]of Object.entries(row.actual)){
      const parts=path.split("/");
      if(parts.length>1)await mkdir(join(root,...parts.slice(0,-1)),{recursive:true});
      await writeFile(join(root,path),value);
    }
    const proof=verifyBimFileInventoryV1(root,Object.entries(row.expected).map(([path,value])=>({path,bytes:Buffer.byteLength(value),sha256:sha(value)})));
    if(row.valid)await expect(proof).resolves.toBeUndefined();else await expect(proof).rejects.toThrow();
  } finally {await rm(root,{recursive:true,force:true});}
});
