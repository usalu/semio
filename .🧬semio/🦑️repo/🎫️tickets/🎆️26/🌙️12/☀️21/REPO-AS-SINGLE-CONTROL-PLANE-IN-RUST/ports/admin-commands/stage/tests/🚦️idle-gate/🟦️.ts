/** ⚖️ Oracle of the native warden reading of the idle gate: the TypeScript rule answers the shared states; `SEMIO_WRITE_VECTORS=1` pins the answers. */
import {expect,test} from "bun:test";
import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import cases from "./🔣️.json" with {type:"json"};
import {HOST_WARDEN_POLICY_V1,hostWardenHoldsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";

test("the pinned answers are the TypeScript answers",()=>{
 const now=1000,smallest=HOST_WARDEN_POLICY_V1.holdMinimumMegabytes;
 const found={smallest,holds:cases.states.map(state=>hostWardenHoldsV1(HOST_WARDEN_POLICY_V1,state===null?null:{...state,atMs:now} as never,smallest,now))};
 const file=join(import.meta.dir,"📌️answers.json");
 if(process.env["SEMIO_WRITE_VECTORS"]==="1")writeFileSync(file,JSON.stringify(found,null,1)+"\n");
 expect(found).toEqual(JSON.parse(readFileSync(file,"utf8")));
});
