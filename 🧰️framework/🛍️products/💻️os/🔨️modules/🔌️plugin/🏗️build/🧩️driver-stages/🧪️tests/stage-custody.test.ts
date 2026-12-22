import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./stage-custody.json" with {type:"json"};
import schema from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json" with {type:"json"};

test("only ordinary read-only completion skips writer custody",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("driver.ts",source,ts.ScriptTarget.Latest,true);
 let callback:ts.ArrowFunction|undefined;
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&ts.isPropertyAccessExpression(node.expression)&&node.expression.name.text==="map"&&node.arguments.length===1&&ts.isArrowFunction(node.arguments[0])&&node.arguments[0].parameters[0]?.name.getText(tree)==="stage")callback=node.arguments[0];node.forEachChild(visit);};visit(tree);
 if(!callback)throw Error("Actual stage mapping required");
 const text=ts.transpileModule("const map="+callback.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const events:string[]=[],control={},store={storage:{}},leaseDirectory="lease";
 const writer=(kind:string)=>async(_storage:unknown,_lease:unknown,c:unknown,body:Function)=>{expect(c).toBe(control);events.push(kind);return body(c);};
 const mapFor=(completion:boolean,factory:boolean)=>Function("completion","factory","stageStorageNames","store","leaseDirectory","withIssuedResourceOperationV1","withCompilerWorkspaceStageWriteV1","withCompilerWorkspaceSharedWriteV1",text+";return map;")(completion?()=>{}:undefined,factory?{}:undefined,schema.definitions.Policy.const.stageStorageNames,store,leaseDirectory,async(c:unknown,body:Function)=>{expect(c).toBe(control);events.push("issued");return body();},writer("reserved"),writer("shared"));
 const blocked=Function("stageStorageNames","store","leaseDirectory","withIssuedResourceOperationV1","withCompilerWorkspaceStageWriteV1","withCompilerWorkspaceSharedWriteV1",text+";return map;")(schema.definitions.Policy.const.stageStorageNames,store,leaseDirectory,async(_c:unknown,body:Function)=>body(),async()=>{throw Error("canceled");},writer("shared"));
 await expect(blocked({name:"model",capacity:"cpu",run:async()=>{throw Error("body executed");}}).run({control})).rejects.toThrow("canceled");
 const db=new Database(":memory:");
 try{db.exec("create table cases(name text,capacity text,completion integer,factory integer,expected text)");for(const row of fixture.cases)db.query("insert into cases values (?,?,?,?,?)").run(row.name,row.capacity,row.completion??false,row.factory??false,row.expect);for(const row of db.query("select * from cases").all() as {name:string,capacity:string,completion:number,factory:number,expected:string}[]){events.length=0;const stage={name:row.name,capacity:row.capacity,run:async(ctx:unknown)=>{expect(ctx).toEqual({control});events.push("body");}};await mapFor(Boolean(row.completion),Boolean(row.factory))(stage).run({control});expect(events).toEqual(row.expected==="direct"?["body"]:row.expected==="issued"?["issued","body"]:["issued",row.expected,"body"]);}}finally{db.close();}
});

test("component pass watches the same declared names and releases the watch",()=>{
 const engine=readFileSync(new URL("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts",import.meta.url),"utf8");
 const db=new Database(":memory:");try{db.exec("create table watched(name text primary key)");for(const name of schema.definitions.Policy.const.stageStorageNames)db.query("insert into watched values (?)").run(name);const rows=db.query("select name from watched order by name").all() as {name:string}[];expect(rows.map(row=>row.name)).toEqual(["browser","describe","model","optimize","stage","transpile"]);expect(engine).toContain("NATIVE_BUILD_DRIVER_POLICY_V1.stageStorageNames.includes(name)");expect(engine).toContain("if (stageWriter && !leaveStorage) throw Error");expect(engine).toContain("leaveStorage?.()");}finally{db.close();}
});

test("ordinary completion still verifies model and browser publication",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("driver.ts",source,ts.ScriptTarget.Latest,true);
 let body:ts.Expression|undefined;const visit=(node:ts.Node)=>{if(ts.isPropertyAssignment(node)&&node.name.getText(tree)==="complete")body=node.initializer;node.forEachChild(visit);};visit(tree);if(!body)throw Error("Actual completion required");
 const code=ts.transpileModule("const complete="+body.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const make=(receipt:unknown,browserPublished:boolean)=>Function("checkFactory","receipt","facet","target","factory","browserPublished","withCompletion",code+";return complete;")(async()=>{},receipt,"browser",{directoryName:"viewer"},undefined,browserPublished,undefined);
 await expect(make(undefined,true)({control:{}})).rejects.toThrow("Actual model and selected browser publication must complete");
 await expect(make({},false)({control:{}})).rejects.toThrow("Actual model and selected browser publication must complete");
 await expect(make({},true)({control:{}})).resolves.toBeUndefined();
});
