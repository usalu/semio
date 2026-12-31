import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import bootstrapCase from "./🔣️bootstrap.json" with {type:"json"};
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

test("the sealed execution admits the real bootstrap selection and retains repository placement",async()=>{
 const processApi=await import("../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),caller=await import("../../../../../../🏗️build/📥️caller/🟦️.ts"),bootstrap=await import("../../../../../../🏗️build/📥️caller/📤️child/🟦️.ts"),planner=await import("../../../../../../🏗️build/🧭️invocation/🟦️.ts");
 const root=process.cwd(),environment={...process.env,SEMIO_BUILD_MODE:"release"},args=bootstrapCase.arguments;
 const planned=planner.parseBuildInvocationV1(args,environment);
 expect(planned.args).not.toContain(bootstrapCase.flag);
 const original=await bootstrap.createBuildBootstrapCapabilitiesV1(root,["repo",...args],environment);
 await processApi.withScriptProcessEnvelope(processApi.createScriptProcessEnvelope({version:1,owner:"test:placement-bootstrap",maximumElapsedMilliseconds:10000},original,Date.now()),async invocation=>{
  expect(caller.readOwnedBuildInvocationV1(root,invocation,args).arguments).toContain(bootstrapCase.flag);
  expect(await issuedCompilerPlacementV1(root,invocation)).toBe("repository");
  expect(()=>caller.readOwnedBuildInvocationV1(root,invocation,args.map(arg=>arg===bootstrapCase.flag?bootstrapCase.invalidValue:arg))).toThrow("undeclared-original-repo-build-selection");
 });
});

 test("browser-site Original binds the repository placement to its exact launch",async()=>{
 const processApi=await import("../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),browser=await import("../../../../../../🎛️commands/🛠️dev/🌱️birth/🌐️browser/🟦️.ts");
 const root=process.cwd(),argv=["dev","browser-site","remodel","release","--compiler-placement=repository"],original=await browser.rootDevBrowserFreshCapabilitiesV1(root,argv,{});
 expect(original).not.toBeNull();
 if(original===null)throw Error("missing browser-site Original");
 expect(original.arguments).toEqual(["repo",...argv]);
 await processApi.withScriptProcessEnvelope(processApi.createScriptProcessEnvelope({version:1,owner:"test:browser-site-placement",maximumElapsedMilliseconds:10000},original,Date.now()),async invocation=>{
  expect(await issuedCompilerPlacementV1(root,invocation)).toBe("repository");
 });
 await expect(browser.rootDevBrowserFreshCapabilitiesV1(root,["dev","browser-site","remodel","release","--compiler-placement=other"],{})).rejects.toThrow();
 await expect(browser.rootDevBrowserFreshCapabilitiesV1(root,["dev","browser-site","remodel","release","--compiler-placement=repository","--compiler-placement=repository"],{})).rejects.toThrow();
 });

 test("dependency ensure retains only its exact issued placement option",async()=>{
 const planner=await import("../../../../../../🏗️build/🧭️invocation/🟦️.ts"),rows=(await import("./🔣️ensure.json",{with:{type:"json"}})).default,db=new Database(":memory:");
 try{for(const row of rows){const oracle=db.query("select case when json_extract(?1,'$[0]')='dependencies' and json_extract(?1,'$[1]')='ensure' and (json_array_length(?1)=2 or json_array_length(?1)=3 and json_extract(?1,'$[2]')='--compiler-placement=repository') then 1 else 0 end accepted").get(JSON.stringify(row.args)) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accepted);if(!row.accepted){expect(()=>planner.parseBuildInvocationV1(row.args,{})).toThrow();continue;}const parsed=planner.parseBuildInvocationV1(row.args,{});expect(parsed.args).toEqual(["dependencies","ensure"]);expect(parsed.launchArgs).toEqual(row.repository?row.args:undefined);expect(planner.readBuildDependencyInvocationV1(parsed.args)).toEqual({mode:"ensure",selection:{kind:"all"}});}}finally{db.close();}
 });

 test("dependency ensure Original carries its exact repository placement",async()=>{
 const processApi=await import("../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),bootstrap=await import("../../../../../../🏗️build/📥️caller/📤️child/🟦️.ts"),caller=await import("../../../../../../🏗️build/📥️caller/🟦️.ts"),root=process.cwd(),args=["dependencies","ensure","--compiler-placement=repository"];
 const original=await bootstrap.createBuildBootstrapCapabilitiesV1(root,["repo",...args],process.env);
 await processApi.withScriptProcessEnvelope(processApi.createScriptProcessEnvelope({version:1,owner:"test:ensure-placement",maximumElapsedMilliseconds:10000},original,Date.now()),async invocation=>{expect(caller.readOwnedBuildInvocationV1(root,invocation,args).arguments).toEqual(["repo",...args]);expect(await issuedCompilerPlacementV1(root,invocation)).toBe("repository");});
 });
