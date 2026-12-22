import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {AsyncLocalStorage} from "node:async_hooks";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./adopted-writer.json" with {type:"json"};
import {adoptedCargoSelectionKeyV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟦️.ts";

test("actual pass inputs reuse only the exact retained selection and storage",async()=>{
 const driver=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");expect(driver).toContain("withRepositoryCargoPassInputsV1(");
 const source=readFileSync(new URL("../../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("dependencies.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="withRepositoryCargoPassInputsV1");if(!node)throw Error("Actual pass input owner required");
 const code=ts.transpileModule(node.getText(tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,events:string[]=[],storage={},foreign={},control={},consumption={kind:"compiler",producer:"artifact",operation:"build"},environment={CARGO_HOME:"/h",CARGO_TARGET_DIR:"/t",CARGO_BUILD_BUILD_DIR:"/b"},row={manifest:"/w/Cargo.toml",cwd:"/w",arguments:["build","--locked"],environment,control},options={workspace:"/w",storage,control};
 const scope={adoptedCargoSelections:new AsyncLocalStorage(),adoptedCargoSelectionKeyV1,requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},requireNativeStorageReservationV1:()=>{},continuationSchema:{const:{maximumInputs:64}},repositoryCargoConsumptionV1:()=>consumption,repositoryCargoManifestArgumentsV1:(_options:unknown,_manifest:string,args:string[])=>args,withRequestedIssuedResourceControlV1:(c:unknown,_ms:number,body:Function)=>body(c),withRepositoryCargoInputsV1:async(request:any,body:Function)=>{events.push("capture");const check=async()=>{events.push("recheck");};return body({control,recheck:check,selections:[request,...request.additionalManifests].map(()=>({configuration:{environment,digest:"digest",recheck:check}}))});}};
 const run=Function(...Object.keys(scope),code+";return withRepositoryCargoPassInputsV1;")(...Object.values(scope)),db=new Database(":memory:");
 try{db.exec("create table oracle(name text,nested text,trace text)");for(const item of fixture.cases)db.query("insert into oracle values (?,?,?)").run(item.name,item.nested,item.expected);
 for(const item of db.query("select * from oracle").all() as {name:string,nested:string,trace:string}[]){events.length=0;await run(options,[row],async()=>{const body=async()=>{events.push("body");};if(item.nested==="none")return body();const innerOptions=item.nested==="foreign"?{...options,storage:foreign}:options,innerRow=item.nested==="changed"?{...row,manifest:"/w/Other.toml"}:row;return run(innerOptions,[innerRow],body);});expect(events.join(",")).toBe(item.trace);}
 }finally{db.close();}
});
