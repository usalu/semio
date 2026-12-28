import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync} from "node:fs";
import {isAbsolute,join} from "node:path";
import schema from "../🧬️barrier/🔣️.json";
import fixture from "./🔣️barrier.json";
import {createDurabilityV1} from "../🟦️.ts";

for(const platform of ["darwin","win32"] as const)test(`concurrent ${platform} barriers keep newer notes`,async()=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts||!isAbsolute(artifacts))throw Error("Issued test artifacts required");
 const root=mkdtempSync(join(artifacts,"barrier-")),db=new Database(":memory:");
 try{
  expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
  const barrier=createDurabilityV1(root,platform);barrier.note(root);const first=barrier.settle();barrier.note(root);await first;
  const afterFirst=barrier.pending();await barrier.settle();const afterSecond=barrier.pending(),actual={afterFirst,afterSecond};
  expect(actual).toEqual(fixture);expect((db.query("select json(?1)=json(?2) as ok").get(JSON.stringify(actual),JSON.stringify(fixture)) as {ok:number}).ok).toBe(1);
  barrier.note(root);const left=barrier.settle();barrier.note(root);const right=barrier.settle();await Promise.all([left,right]);expect(barrier.pending()).toBe(0);
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
