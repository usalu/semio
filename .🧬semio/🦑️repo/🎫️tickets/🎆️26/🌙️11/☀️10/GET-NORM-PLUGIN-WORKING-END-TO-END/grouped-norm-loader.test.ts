import {test,expect} from "bun:test";
import {mkdtemp,writeFile,rm} from "node:fs/promises";
import {join} from "node:path";
import {loadGroupedNormReplayV1} from "./grouped-norm-loader.ts";

test("held gate integrity rejects partial and altered copies",async()=>{
 const directory=await mkdtemp(join(import.meta.dirname,"🗑️generated/gate-test-"));
 try{
  expect((await loadGroupedNormReplayV1(directory)).held).toBe(false);
  await writeFile(join(directory,"grouped-norm-replay.ts"),"altered");
  await expect(loadGroupedNormReplayV1(directory)).rejects.toThrow("integrity validation");
  await writeFile(join(directory,"grouped-norm-verdict.ts"),"altered");
  await expect(loadGroupedNormReplayV1(directory)).rejects.toThrow("integrity validation");
 }finally{await rm(directory,{recursive:true,force:true});}
});
