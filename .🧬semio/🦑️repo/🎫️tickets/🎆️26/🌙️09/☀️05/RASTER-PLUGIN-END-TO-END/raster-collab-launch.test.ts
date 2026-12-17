import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, writeFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { planRasterCollaboration } from "./raster-collab-launch.ts";

test("release preflight binds command, receipt and retained component before issuing a plan", async () => {
 const root=join(import.meta.dir,"🗑️generated"); await mkdir(root,{recursive:true}); const dir=await mkdtemp(join(root,"collab-plan-"));
 try {
  const artifact=join(dir,"semio_hub_raster_component.wasm"), receiptPath=join(dir,"receipt.json"), capturePath=join(dir,"capture.json");
  const bytes=Buffer.from("fixture"), sha=(value:Buffer)=>createHash("sha256").update(value).digest("hex"); await writeFile(artifact,bytes);
  const release=["build","-p","semio-hub-raster-component","--target","wasm32-wasip2","--profile","release"];
  const write=async(args:string[],receiptArgs=args)=>{const receipt=Buffer.from(JSON.stringify({args:receiptArgs,strings:[artifact],units:[{message:{filenames:[artifact]},artifacts:[{path:0,sha256:sha(bytes)}]}]}));await writeFile(receiptPath,receipt);await writeFile(capturePath,JSON.stringify({command:args,exit:{status:0},receipt:{path:receiptPath,sha256:sha(receipt)}}));};
  await write(release);const plan=await planRasterCollaboration(capturePath,root,"raster-collab-entry.ts");expect(plan.sha256).toBe(sha(bytes));expect(plan.argv.slice(0,5)).toEqual(["repo","run","os-hub:dev-collaboration","--configuration=release","--exclude-dependencies"]);
  const prototype=release.slice(0,-2);await write(prototype);await expect(planRasterCollaboration(capturePath,root,"x")).rejects.toThrow("release capture");
  await write(release,prototype);await expect(planRasterCollaboration(capturePath,root,"x")).rejects.toThrow("commands must agree");
  await write(release);await writeFile(artifact,"altered");await expect(planRasterCollaboration(capturePath,root,"x")).rejects.toThrow("captured compiler artifact");
  await expect(planRasterCollaboration(join(import.meta.dir,"raster-collab-entry.ts"),root,"x")).rejects.toThrow();
 } finally {await rm(dir,{recursive:true,force:true});}
});
