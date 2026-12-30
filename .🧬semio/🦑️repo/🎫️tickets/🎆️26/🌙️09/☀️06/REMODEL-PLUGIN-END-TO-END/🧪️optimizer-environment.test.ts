import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
const file="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts",tree=ts.createSourceFile(file,readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true),node=tree.statements.find((row):row is ts.FunctionDeclaration=>ts.isFunctionDeclaration(row)&&row.name?.text==="optimizeComponentCoresV1");
if(!node)throw Error("optimizer missing");
const js=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return optimizeComponentCoresV1",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const run=new Function("checkResourceLeaseControl","COMPONENT_PROFILE_POLICIES",js)(()=>{},{release:{shipped:true}});
test("optimizer respects the declared environment and process fallback when optional environment is absent",async()=>{
 const old=process.env.SEMIO_WASM_OPT;try{process.env.SEMIO_WASM_OPT="0";const work={control:{},deliverable:{profile:"release"}};expect(await run(work,{})).toBeNull();process.env.SEMIO_WASM_OPT="1";expect(await run({...work,environment:{SEMIO_WASM_OPT:"0"}},{})).toBeNull();}finally{if(old===undefined)delete process.env.SEMIO_WASM_OPT;else process.env.SEMIO_WASM_OPT=old;}
});
