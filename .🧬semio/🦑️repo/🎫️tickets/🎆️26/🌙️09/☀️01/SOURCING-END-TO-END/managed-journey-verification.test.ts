import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { managedJourneyVerification } from "./managed-journey-verification.ts";

test("managed journeys refuse absent custody records and non-direct owner", async()=>{
 const generated=join(import.meta.dir,"🗑️generated"),owner=await mkdtemp(join(generated,"gate-owner-")),managed=join(generated,`managed-${Date.now()}`),out=join(managed,"journeys");
 try{
  await mkdir(out,{recursive:true});await writeFile(join(owner,"owner.pid"),`${process.pid}\n`);
  await expect(managedJourneyVerification(process.cwd(),out,owner)).rejects.toThrow("Managed readiness and keeper records required");
  const nested=join(owner,"nested");await mkdir(nested);
  await expect(managedJourneyVerification(process.cwd(),out,nested)).rejects.toThrow("Owner must be a direct generated attempt");
 }finally{await rm(owner,{recursive:true,force:true});await rm(managed,{recursive:true,force:true});}
});
