import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {nextActivationReceipt,playgroundSessionStagedOutputPath,publishActivationReceipt,readActivationReceipt} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📜️receipt.ts";
import {exactSpaceCreateArtifactArgs} from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🌐️browser-host/🏗️staging/📋️space.ts";

test("activation receipts keep warm timestamps and publish once",()=>{
 const dir=mkdtempSync(join(import.meta.dir,"🗑️generated","light-activation-"));
 try{const items=[{pluginId:"space",artifactSha256:"a".repeat(64)}];
  const first=nextActivationReceipt("s","prototype",items,undefined,10),warm=nextActivationReceipt("s","prototype",items,first,20);
  expect(warm).toEqual(first);expect(publishActivationReceipt(dir,first)).toBe(true);expect(publishActivationReceipt(dir,warm)).toBe(false);expect(readActivationReceipt(dir)).toEqual(first);
  expect(playgroundSessionStagedOutputPath(dir,"s")).toBe(join(dir,"s","🎮️playground-session","🟦️.ts"));
 }finally{rmSync(dir,{recursive:true,force:true});}
});
test("Space descriptor requires exactly the authored command arguments",()=>{
 const value=(args:unknown[])=>({manifest:{apps:[{commands:[{id:"createArtifact",args}]}]}});
 expect(exactSpaceCreateArtifactArgs(value([{id:"name"},{id:"kindChoice"}]))).toBe(true);
 expect(exactSpaceCreateArtifactArgs(value([{id:"kindChoice"},{id:"name"}]))).toBe(false);
 expect(exactSpaceCreateArtifactArgs(value([{id:"name"}]))).toBe(false);
 expect(exactSpaceCreateArtifactArgs(null)).toBe(false);
});
