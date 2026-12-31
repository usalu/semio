/** 🧰 Reads only authenticated release assets for local browser fixture hosts. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

export async function readShellTestAssets(directory:string){
  const receipt=Bun.file(join(directory,".ifc-poc.json"));
  if(await receipt.exists()){
    const manifest=await receipt.bytes();
    const pin=createHash("sha256").update(manifest).digest("hex");
    return readPinnedStandaloneIfcSite(directory,pin);
  }
  const {files}=await inspectStandaloneIfcPages(directory);
  return new Map(await Promise.all(files.map(async row=>{
    const data=await readFile(join(directory,row.path));
    assert.equal(createHash("sha256").update(data).digest("hex"),row.sha256);
    return [row.path,data] as const;
  })));
}
