/** 🔂️ Contract: the discovery of one owner runs inside one observation round, so the probes it repeats (an import resolution asks the same directories again and again) reach the file system once; the rows the owner consumed are the same, and an owner observed through a double without rounds still runs. Measured on the real memo's owners: 61.8 s outside a round, 3.9 s inside, for the same 12,018 rows.
 * @see ../../🟦️.ts `observeOwnerFactsMemoizedV1`
 * @see ../../../../👁️observation/🟨️.mjs `roundAnswerV1` */
import {expect,test} from "bun:test";
import ts from "typescript";
import * as observation from "../../../ob/🟨️.mjs";
import {observeOwnerFactsMemoizedV1} from "../../🟦️.ts";

const probing=(counts:{files:number})=>{const base=ts.sys;return observation.observedTypeScriptHost({...base,fileExists:(path:string)=>{counts.files++;return base.fileExists(path);}});};
const ask=(key:string,hostCounts:{files:number},rounds:boolean)=>observeOwnerFactsMemoizedV1({key,hold:async()=>false,observation:rounds?(observation as never):{captureObservedSourceInputsV1:observation.captureObservedSourceInputsV1,retainObservedRowsV1:observation.retainObservedRowsV1} as never,observe:async()=>{
 const host=probing(hostCounts);let answers=0;
 for(let at=0;at<200;at++)if(host.fileExists(import.meta.path))answers++;
 for(let at=0;at<50;at++)host.fileExists(import.meta.path+".missing-"+(at%5));
 return{answers};
}} as never);

test("the 250 probes of one discovery reach the file system once per distinct path inside the round, and 250 times without one; the owner's answer is the same",async()=>{
 const withRound={files:0},without={files:0};
 const first=await ask("round",withRound,true),second=await ask("plain",without,false);
 expect(first).toEqual({answers:200});expect(second).toEqual(first);
 expect(without.files).toBe(250);
 expect(withRound.files).toBe(6);
});

test("a rounds-free observation double still runs the discovery",async()=>{
 const counts={files:0};
 expect(await ask("double",counts,false)).toEqual({answers:200});
});

// proof build 1795913360.501184: a result is never reused for another build of the siblings this file reads
