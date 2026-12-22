import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {compilerPlacementFromArgumentsV1,issuedCompilerPlacementV1} from "../🟦️.ts";

test("only one explicit repository placement selects the repository image",()=>{
 const db=new Database(":memory:"),valid=new Ajv({strict:true}).compile(schema.definitions.Placement);
 try{for(const row of cases){const head=row.args.slice(0,row.args.indexOf("--")<0?undefined:row.args.indexOf("--")),sql=db.query("select case when sum(value like '--compiler-placement=%')=0 then 'registered' when sum(value like '--compiler-placement=%')=1 and sum(value='--compiler-placement=repository')=1 then 'repository' else null end placement from json_each(?1)").get(JSON.stringify(head)) as {placement:string|null};expect(compilerPlacementFromArgumentsV1(row.args),JSON.stringify(row.args)).toBe(row.placement);expect(sql.placement).toBe(row.placement);if(row.placement)expect(valid(row.placement)).toBe(true);}}finally{db.close();}
});

test("placement follows only the issued original launch",async()=>{
 const processApi=await import("../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),caller=await import("../../../../../../🏗️build/📥️caller/🟦️.ts"),workspace=process.cwd(),args=["dev","playground","flow","react","prototype","--compiler-placement=repository"],caps=caller.createNativeBuildCallerCapabilitiesV1(workspace,args,"nx",{...process.env,SEMIO_BUILD_MODE:"prototype"});
 const run=(value:typeof caps)=>processApi.withScriptProcessEnvelope(processApi.createScriptProcessEnvelope({version:1,owner:"test:compiler-placement",maximumElapsedMilliseconds:10000},value,Date.now()),invocation=>issuedCompilerPlacementV1(workspace,invocation));
 expect(await run(caps)).toBe("repository");
 await expect(run({...caps,launches:[["repo","dev","playground","other"]]})).rejects.toThrow();
});
