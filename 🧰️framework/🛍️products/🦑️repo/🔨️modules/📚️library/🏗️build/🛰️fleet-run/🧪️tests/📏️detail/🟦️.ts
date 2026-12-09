/** 📏️ Contract: the detail of a local row of the fleet type check reaches its line up to the land policy limit, so the cause of an incomplete fleet observation is not cut off after 300 characters.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readLandPolicyV1} from "../../../🚉️land/🟦️.ts";
import type {LandRemotePortV1} from "../../../🚉️land/🛰️remote/🟦️.ts";
import {typecheckViaFleetV1} from "../../🟦️.ts";

test("a detail longer than 300 characters survives up to the land policy limit and is cut there",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-fleet-detail-"));
 try{
  mkdirSync(join(directory,"lib"),{recursive:true});writeFileSync(join(directory,"lib","a.ts"),"a");
  const limit=readLandPolicyV1().gates.remote.detailCharacters,ask=(detail:string)=>typecheckViaFleetV1({root:directory,environment:{},touched:{check:["lib/a.ts"],pairs:[]},language:"en"},{remote:(async()=>({kind:"unavailable",reason:"infrastructure",detail})) as LandRemotePortV1});
  expect(limit).toBeGreaterThan(300);
  expect((await ask("y".repeat(800))).ran).toEqual({where:"local",reason:"infrastructure",detail:"y".repeat(800)});
  expect((await ask("x".repeat(limit+500))).ran).toEqual({where:"local",reason:"infrastructure",detail:"x".repeat(limit)});
 }finally{rmSync(directory,{recursive:true,force:true});}
});
