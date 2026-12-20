import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {AsyncLocalStorage} from "node:async_hooks";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};
import {adoptedCargoSelectionKeyV1} from "../../🟦️.ts";

test("retained input accepts only its exact adopted selection and never falls back",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("dependencies.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="withAdoptedRepositoryCargoInputsV1");if(!node)throw Error("Actual adopted input owner required");
 const code=ts.transpileModule(node.getText(tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,context=new AsyncLocalStorage<Map<object,Map<string,unknown>>>(),storage={},control={},consumption={kind:"compiler",producer:"artifact",operation:"build"},environment={CARGO_HOME:"/h",CARGO_TARGET_DIR:"/t",CARGO_BUILD_BUILD_DIR:"/b"},args=["build","--locked"],selected={manifest:"/w/Cargo.toml",cwd:"/w",arguments:args,configuration:{recheck:async()=>{}}},entry={selection:selected,environment};
 const scope={adoptedCargoSelections:context,adoptedCargoSelectionKeyV1,requireIssuedResourceControlInvocationV1:()=>{},requireNativeStorageReservationV1:()=>{},withRequestedIssuedResourceControlV1:(_control:unknown,_ms:number,body:(control:unknown)=>unknown)=>body(control),withIssuedResourceOperationV1:(_control:unknown,body:()=>unknown)=>body()};
 const run=Function(...Object.keys(scope),code+";return withAdoptedRepositoryCargoInputsV1;")(...Object.values(scope)),key=adoptedCargoSelectionKeyV1(selected.manifest,selected.cwd,args,consumption as never,environment),db=new Database(":memory:");
 try{db.exec("create table oracle(name text, accepted integer)");for(const row of fixture.cases)db.query("insert into oracle values (?,?)").run(row.name,Number(row.accepted));for(const row of fixture.cases){let called=0;const options={manifest:row.manifest,cwd:"/w",args,consumption,environment,storage,control,invocation:{}};let accepted=false;try{accepted=await context.run(new Map([[storage,new Map([[key,entry]])]]),()=>run(options,async()=>{called++;return true;}));}catch{}const expected=(db.query("select accepted from oracle where name=?").get(row.name) as {accepted:number}).accepted===1;expect(accepted).toBe(expected);expect(called).toBe(Number(expected));}}
 finally{db.close();}
});

test("retained pass roster refuses an unadopted member before effects",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("dependencies.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="withAdoptedRepositoryCargoPassInputsV1");if(!node)throw Error("Actual adopted pass owner required");
 const code=ts.transpileModule(node.getText(tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,context=new AsyncLocalStorage<Map<object,Map<string,unknown>>>(),storage={},control={},consumption={kind:"compiler",producer:"artifact",operation:"build"},environment={CARGO_HOME:"/h",CARGO_TARGET_DIR:"/t",CARGO_BUILD_BUILD_DIR:"/b"},args=["build"],rows=fixture.cases.map(row=>({manifest:row.manifest,cwd:"/w",arguments:args,environment,control}));let rechecks=0;
 const scope={adoptedCargoSelections:context,adoptedCargoSelectionKeyV1,requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},requireNativeStorageReservationV1:()=>{},continuationSchema:{const:{maximumInputs:64}},repositoryCargoConsumptionV1:()=>consumption,repositoryCargoManifestArgumentsV1:(_o:unknown,_m:string,a:string[])=>a,withRequestedIssuedResourceControlV1:(_control:unknown,_ms:number,body:(control:unknown)=>unknown)=>body(control)};
 const run=Function(...Object.keys(scope),code+";return withAdoptedRepositoryCargoPassInputsV1;")(...Object.values(scope)),key=adoptedCargoSelectionKeyV1(rows[0]!.manifest,"/w",args,consumption as never,environment),entry={selection:{configuration:{recheck:async()=>{rechecks++;}}}},owners=new Map([[storage,new Map([[key,entry]])]]);let calls=0;
 const result=await context.run(owners,()=>run({workspace:"/w",storage,control,invocation:{}},[rows[0]],async()=>{calls++;return "ok";}));expect(result).toBe("ok");expect(rechecks).toBe(2);expect(calls).toBe(1);
 await expect(context.run(owners,()=>Promise.resolve().then(()=>run({workspace:"/w",storage,control,invocation:{}},rows,async()=>{calls++;})))).rejects.toThrow("Original adopted Cargo pass roster required");expect(calls).toBe(1);
});
