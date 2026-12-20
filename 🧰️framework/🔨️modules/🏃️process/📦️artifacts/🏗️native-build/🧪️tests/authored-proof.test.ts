import {expect,test} from "bun:test";
import Ajv from "ajv";
import rows from "./authored-proof.json" with {type:"json"};
import {readCargoArtifactAuthoredPlanV1,verifyCompletedCargoCheckSourcesV1,type CargoArtifactPlanV1} from "../🟦️.ts";

test("authored observation requires a live issued plan",async()=>{
 await expect(readCargoArtifactAuthoredPlanV1({} as CargoArtifactPlanV1)).rejects.toThrow("Live owned Cargo artifact plan required");
});

test("only a successful uncancelled check settles empty generated debt",async()=>{
 expect(new Ajv().validate({type:"array",items:{type:"object",required:["name","command","status","cancelled","accepted"],properties:{name:{type:"string"},command:{type:"string"},status:{type:"integer"},cancelled:{type:"boolean"},accepted:{type:"boolean"}},additionalProperties:false}},rows)).toBe(true);
 for(const row of rows){const invocation={manifest:"/source/Cargo.toml",cwd:"/source",command:"cargo",args:[row.command],buildDirectory:null,builtAtMs:0,status:row.status,cancelled:row.cancelled,units:[],buildScripts:[]};const run=()=>verifyCompletedCargoCheckSourcesV1("/receipt",invocation,"/cargo",()=>{throw Error("unexpected physical operation")},{} as never,new Map(),"/root",{} as never);if(row.accepted)await expect(run(),row.name).resolves.toBeUndefined();else await expect(run(),row.name).rejects.toThrow("Successful original Cargo check required");}
});
