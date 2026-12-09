/** 📏️ Contract: the detail of an unavailable fleet answer of the Rust gate reaches its line up to the land policy limit, so the cause of an incomplete fleet observation is not cut off after 300 characters.
 * @see ../../🚦️gate/🟦️.ts */
import {expect,test} from "bun:test";
import {readLandPolicyV1} from "../../../🚉️land/🟦️.ts";
import {rustFleetPortV1,type RustFleetRequestV1} from "../../🚦️gate/🟦️.ts";

const request:RustFleetRequestV1={group:{id:0,crates:["base"],jobs:1,workspace:"✏️s/Cargo.toml"},phase:"check",changeset:{entries:[],bytes:new Map()} as never,language:"en"};
const unavailable=async(detail:string)=>rustFleetPortV1("/nowhere",{},{directories:new Map()} as never,{offload:(()=>Promise.resolve({kind:"local",reason:"infrastructure",detail})) as never})(request);

test("a detail longer than 300 characters survives up to the land policy limit and is cut there",async()=>{
 const limit=readLandPolicyV1().gates.remote.detailCharacters,long="x".repeat(limit+500);
 expect(limit).toBeGreaterThan(300);
 expect(await unavailable("y".repeat(800))).toEqual({kind:"unavailable",reason:"infrastructure",detail:"y".repeat(800)});
 expect(await unavailable(long)).toEqual({kind:"unavailable",reason:"infrastructure",detail:"x".repeat(limit)});
 expect(await unavailable("short")).toEqual({kind:"unavailable",reason:"infrastructure",detail:"short"});
});
