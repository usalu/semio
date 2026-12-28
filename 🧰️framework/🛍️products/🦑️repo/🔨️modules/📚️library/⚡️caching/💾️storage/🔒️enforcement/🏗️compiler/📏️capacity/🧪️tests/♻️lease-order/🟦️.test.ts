import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFile} from "node:fs/promises";
import {runInNewContext} from "node:vm";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};

test("compiler recovery uses its own capture area and always cleans it",async()=>{
 const source=await readFile(new URL("../../♻️recovery/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("recovery.ts",source,ts.ScriptTarget.Latest,true);
 const entry=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="recoverCompactCompilerHeadroomV1");
 expect(entry).toBeDefined();
 const compiled=ts.transpileModule(entry!.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022},reportDiagnostics:true});expect(compiled.diagnostics).toEqual([]);
 const db=new Database(":memory:");
 try{for(const row of fixture){
  const events:string[]=[],storage={backing:{root:"/compiler",maximumPhysicalBytes:100},allocation:{kind:"compiler-workspace",bytes:10},recheck:async()=>{}},control={signal:new AbortController().signal};let available=0;
  const ports={checkScriptInvocation:()=>{},checkResourceLeaseControl:()=>{},requireIssuedResourceControlInvocationV1:()=>{},requireNativeStorageReservationV1:()=>{},requireCompilerWriterCustodyV1:()=>{},readBuildMode:(v:string)=>v,schema:{definitions:{Protocol:{const:{maximumDeletionBytes:100,maintenanceRetainedBytes:0,maximumMaintenancePasses:1}}}},scratchSchema:{definitions:{Protocol:{const:{previewEnvironment:"PREVIEW",retireEnvironment:"RETIRE"}}}},process:{env:{},stderr:{write:()=>{}}},nativeStatfsV1:async()=>({bavail:BigInt(available),bsize:1n}),unitCacheRootV1:()=>"/compiler/units",requireNativeStoragePathV1:(root:string,path:string)=>{expect(path.startsWith(root+"/")).toBe(true);},resolveLanguageV1:()=>({language:"en"}),CATALOG_LANGUAGES_V1:[],reclaimSealedModulesV1:async()=>{},sameCallerCheckoutV1:()=>false,repositoryCompilerLayoutV1:(_root:string,mode:string)=>({captureDirectory:"/compiler/captures",buildDirectory:"/compiler/"+mode,targetDirectory:"/compiler/target"}),mkdir:async()=>{events.push("mkdir");},mkdtemp:async()=>{events.push("capture");if(row.failure==="setup-full")throw Object.assign(Error("full"),{code:"ENOSPC"});return "/compiler/captures/cr-test";},join:(...parts:string[])=>parts.join("/"),lstat:async()=>({isDirectory:()=>true,isSymbolicLink:()=>false}),machinePathV1:()=>"/leases",retireInactiveCargoStoreV1:async(options:{artifactDirectory:string})=>{expect(options.artifactDirectory).toBe("/compiler/captures/cr-test");events.push("retire");if(row.failure==="other")throw Error("retirement failed");if(row.failure==="capture-full")throw Object.assign(Error("full"),{code:"ENOSPC"});available=10;return{logicalBytes:1,availableBytes:10,units:1};},rm:async()=>{events.push("cleanup");}};
  const recover=runInNewContext(compiled.outputText+"; recoverCompactCompilerHeadroomV1",ports) as (...args:unknown[])=>Promise<void>;
  let rejected=false;try{await recover("/workspace","prototype",{},control,storage);}catch{rejected=true;}
  const oracle=db.query("select case when ?1='setup-full' then json_array('mkdir','capture') else json_array('mkdir','capture','retire','cleanup') end as events, ?1='other' as rejected").get(row.failure) as {events:string;rejected:number};
  expect(events).toEqual(row.events);expect(events).toEqual(JSON.parse(oracle.events));expect(rejected).toBe(row.rejected);expect(Number(rejected)).toBe(oracle.rejected);
 }}finally{db.close();}
});
