/** 🧾 Verify that authored disk-watermark publication matches its schema and public native reader. */
import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import fixture from "./disk-watermark-publication.json";
import {createDiskWatermarkV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json";

const [repo,workspace,scratch]=process.argv.slice(2);
assert.ok(repo && workspace && scratch);
const verify=new Ajv({strict:false}).compile({$defs:schema.$defs,$ref:"#/$defs/State"});
const states:unknown[]=[];
const controller=createDiskWatermarkV1({
 platform:process.platform,pid:process.pid,facts:()=>fixture.measurement,now:Date.now,
 override:()=>({source:"default"}),lease:()=>undefined,write:()=>undefined,publish:state=>states.push(state),
 run:async()=>{throw Error("Observe mode cannot run collection");},
});
controller.tick("observe");
const [state]=states;
assert.ok(verify(state),JSON.stringify(verify.errors));
assert.deepEqual(controller.state().volume,fixture.expectedVolume);
assert.equal(verify({...controller.state(),volume:fixture.measurement}),false);
const directory=mkdtempSync(join(scratch,"dws-"));
try {
 const warden=join(directory,"warden");
 mkdirSync(warden);
 writeFileSync(join(warden,"disk-watermark.json"),JSON.stringify(state));
 for(const language of ["en","de"]){
  const stdout=execFileSync(repo,["--repo",workspace,`--lang=${language}`,"capacity","status","--json"],{
   env:{...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:directory},timeout:15000,
  });
  assert.deepEqual(JSON.parse(stdout.toString()).disk.volume,fixture.expectedVolume);
 }
} finally {
 rmSync(directory,{recursive:true,force:true});
}
