import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import ts from "typescript";
import {transform} from "esbuild";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {relative,resolve,join} from "node:path";
import * as routing from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl} from "@semio-tech/process/leases";
import {withBuildTestInvocationV1} from "@semio-tech/process/testing/invocation";
import schema from "./📋️schema.json";
import corpus from "./🔣️.json";

const source=await readFile(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("admission.ts",source,ts.ScriptTarget.Latest,true);

test("Cargo admission corpus validates against its schema",()=>{expect(new Ajv({strict:true}).compile(schema)(corpus)).toBe(true);});

test("generated budget child callbacks pass their actual received Original to the first phase boundary",async()=>{
 const fixtureSource=await readFile(new URL("../../../../🧪️tests/⏱️process-budgets/🟦️.ts",import.meta.url),"utf8"),fixtureTree=ts.createSourceFile("process-budgets.ts",fixtureSource,ts.ScriptTarget.Latest,true),callbacks:string[]=[],mocks:string[]=[];const visit=(node:ts.Node)=>{if(ts.isTemplateExpression(node)){const text=node.head.text+node.templateSpans.map(row=>"null"+row.literal.text).join(""),tree=ts.createSourceFile("generated-budget.ts",text,ts.ScriptTarget.Latest,true),scan=(item:ts.Node)=>{if(ts.isCallExpression(item)&&ts.isIdentifier(item.expression)&&item.expression.text==="receiveScriptProcessInvocation"&&item.arguments[1]?.getText(tree).includes("runRepositoryCargoTests("))callbacks.push(item.arguments[1]!.getText(tree));if(ts.isPropertyAssignment(item)&&item.name.getText(tree)==="runRepositoryCargoTests"&&ts.isArrowFunction(item.initializer))mocks.push(item.initializer.getText(tree));ts.forEachChild(item,scan);};scan(tree);}ts.forEachChild(node,visit);};visit(fixtureTree);expect(callbacks.length).toBe(corpus.receiverCallbacks);expect(mocks.length).toBe(1);
 const entry=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="runRepositoryCargoTests");if(!entry||!ts.isFunctionDeclaration(entry)||!entry.body)throw Error("Actual Cargo receiver entry required");const prefix="function entry(invocation){"+entry.body.statements.slice(0,2).map(row=>row.getText(tree)).join("\n")+"return phaseControl;}",code=ts.transpileModule(prefix,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,bindings={...routing,checkResourceLeaseControl},receive=new Function(...Object.keys(bindings),code+";return entry;")(...Object.values(bindings));
 await withBuildTestInvocationV1(async original=>{for(const callback of callbacks){for(const code of [ts.transpileModule("const callback="+callback,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,(await transform("const callback="+callback,{loader:"ts",target:"es2022"})).code]){let calls=0;const run=new Function("runRepositoryCargoTests","process",code+";return callback;")(async(_packages:unknown,_cwd:unknown,invocation:routing.ScriptInvocation)=>{expect(invocation).toBe(original);routing.requireIssuedResourceControlInvocationV1(receive(invocation),invocation);calls++;},process);await run(original);expect(calls).toBe(1);}}
 for(const code of [ts.transpileModule("const mock="+mocks[0],{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,(await transform("const mock="+mocks[0],{loader:"ts",target:"es2022"})).code]){let effects=0;const values={...routing,console:{log:()=>{effects++;}}},mock=new Function(...Object.keys(values),code+";return mock;")(...Object.values(values));await mock([],"/fixture",original,[]);expect(effects).toBeGreaterThan(0);effects=0;let refused=false;try{await mock([],"/fixture",original.control,[]);}catch{refused=true;}expect(refused).toBe(true);expect(effects).toBe(0);}routing.checkScriptInvocation(original);});
});

test("Cargo test preparation owns the schema-declared compile-phase budget and never the test-level deadline",()=>{
 const owner=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="runRepositoryCargoTests");if(!owner)throw Error("Actual Cargo test owner required");
 const body=owner.getText(tree);expect(body).toContain("buildPreparationBudgetMs(");expect(body).not.toContain("testLevelBudgetMs(");
});

test("profile owner preserves workspace metadata policy against SQLite",()=>{
 const entry=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="cargoProfileOwnerV1");if(!entry)throw Error("Actual Cargo profile owner required");
 const code=ts.transpileModule(entry.getText(tree).replace("export function","function"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of corpus.profileOwners){const bindings={relative,resolve,join,cargoWorkspaceForManifest:()=>({manifest:row.owner}),readFileSync:()=>row.repository?"repository":"isolated",runtimeParseTomlV1:(value:string)=>value==="repository"?{workspace:{metadata:{semio:{repository:true}}}}:{workspace:{}}},owner=new Function(...Object.keys(bindings),code+";return cargoProfileOwnerV1;")(...Object.values(bindings));const kind=(db.query("select case when ? then 'repository' else 'isolated' end kind").get(Number(row.repository)) as {kind:string}).kind;expect(owner("/fixture",row.manifest)).toEqual({owner:row.owner,kind});}}finally{db.close();}
});
