import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {AsyncLocalStorage} from "node:async_hooks";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};
import {adoptedCargoSelectionKeyV1} from "../../🟦️.ts";

test("the compiler lane borrows only its exact retained selection",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("dependencies.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="withRepositoryCargoLaneSelectionV1");if(!node)throw Error("Actual retained lane owner required");
 const code=ts.transpileModule(node.getText(tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,context=new AsyncLocalStorage<Map<object,Map<string,unknown>>>(),storage={},control={},consumption={kind:"compiler",producer:"artifact",operation:"build"},environment={CARGO_HOME:"/h",CARGO_TARGET_DIR:"/t",CARGO_BUILD_BUILD_DIR:"/b"},args=["build","--locked"],entry={selection:{configuration:{recheck:async()=>{checks++;}}},environment};
 let checks=0,lanes=0;const options={workspace:"/w",storage,control,invocation:{}},base={storage,environment},lane={environment:{...environment,CARGO_TARGET_DIR:"/lane"}},scope={adoptedCargoSelections:context,adoptedCargoSelectionKeyV1,requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},repositoryCargoManifestArgumentsV1:(_o:unknown,_m:string,a:string[])=>a,repositoryCargoConsumptionV1:()=>consumption,withRequestedIssuedResourceControlV1:(c:unknown,_ms:number,body:Function)=>body(c),recheckRepositoryCompilerStoreLaneV1:async()=>{lanes++;},repositoryCargoConfigurationLaneArgumentsV1:async()=>args};
 const run=Function(...Object.keys(scope),code+";return withRepositoryCargoLaneSelectionV1;")(...Object.values(scope)),key=adoptedCargoSelectionKeyV1("/w/Cargo.toml","/w",args,consumption as never,environment),db=new Database(":memory:");
 try{db.exec("create table oracle(name text, accepted integer)");for(const row of fixture.cases)db.query("insert into oracle values (?,?)").run(row.name,Number(row.accepted));for(const row of fixture.cases){checks=0;lanes=0;let called=0;const request={manifest:row.manifest,cwd:"/w",arguments:args,environment,control};let accepted=false;try{accepted=await context.run(new Map([[storage,new Map([[key,entry]])]]),()=>run(options,base,lane,request,async(input:{environment:typeof environment})=>{called++;expect(input.environment.CARGO_TARGET_DIR).toBe("/lane");return true;}));}catch{}const expected=(db.query("select accepted from oracle where name=?").get(row.name) as {accepted:number}).accepted===1;expect(accepted).toBe(expected);expect(called).toBe(Number(expected));expect(checks).toBe(expected?3:0);expect(lanes).toBe(expected?3:0);}}
 finally{db.close();}
});
