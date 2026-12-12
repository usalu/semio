import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {withHostPlatformOutputsV1} from "../🟦️.ts";
import {projectBuildTargetForNxV1} from "../../../🟨️.mjs";
import project from "../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/📋️project.json" with {type:"json"};
import cacheSchema from "../../🏃️execution/🧬️schema/💾️cache.json" with {type:"json"};
import Ajv from "ajv";

test("the Describe driver owns emitter freshness for each bound host",()=>{
 const target=project.targets.build,db=new Database(":memory:");
 const oracle=db.query(`select replace(json_extract(?1, '$.options.command'), '{hostPlatform}', ?2) command,
 json_extract(?1, '$.cache') cache, json_array_length(?1, '$.metadata.semio.hostPlatformOutputsV1.outputs.' || ?2) outputs`);
 try{
  for(const host of ["darwin","linux","win32"] as const){
   const {options,cache,outputs}=withHostPlatformOutputsV1(target,host);
   const projected=projectBuildTargetForNxV1({execution:{kind:"command",command:options.command,forwardAllArgs:false},cache,outputs},"build");
   expect(projected.cache).toBe(false);
   expect(projected.outputs).toEqual([]);
   expect({command:projected.options?.command,cache:Number(projected.cache),outputs:projected.outputs!.length}).toEqual(oracle.get(JSON.stringify(target),host));
   expect(()=>withHostPlatformOutputsV1({...target,cache:true},host)).toThrow("Cached host output declaration requires an output for every host");
  }
  expect(new Ajv({strict:true}).validate(cacheSchema,target.metadata.semio.cache)).toBe(true);
  expect(target.metadata.semio.cache).toEqual({version:1,class:"driver-owned",reason:"freshness-owned-by-driver"});
 }finally{db.close();}
});
