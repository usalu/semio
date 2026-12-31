import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../../../../../🏗️build/🧬️schema/📥️caller.json" with {type:"json"};
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../🏗️build/📥️caller/🟦️.ts";
import {readNativeCallerAuthorityV1,type NativeOrchestrationCallerV1} from "../🟦️.ts";

test("issued orchestration tools retain schema validated identity",()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:false}).compile(schema),oracle=db.query<{ok:number},[string]>("select length(?1) between 1 and 32 and substr(?1,1,1) glob '[a-z]' and ?1 not glob '*[^a-z0-9-]*' as ok");
 try{for(const tool of ["semio","nx","bazel"]){const issued=createNativeBuildCallerCapabilitiesV1(process.cwd(),["exec","--","repo","entry.ts"],tool,{SEMIO_BUILD_MODE:"release"});const witness:NativeOrchestrationCallerV1=issued;expect(validate(issued)).toBe(true);expect(oracle.get(tool)!.ok).toBe(1);const actual=readNativeCallerAuthorityV1(witness);expect(actual.role).toBe("build-orchestration");expect(actual.original===witness).toBe(true)}
  const valid=createNativeBuildCallerCapabilitiesV1(process.cwd(),["run","site:release"],"semio",{SEMIO_BUILD_MODE:"release"});for(const tool of ["Semio","","x/other"]){const invalid={...valid,tool};expect(validate(invalid)).toBe(false);expect(oracle.get(tool)!.ok).toBe(0);expect(()=>readNativeCallerAuthorityV1(invalid)).toThrow()}
 }finally{db.close()}
});
