/** 🔚️ Retirement: the continuation transactions a native build opens are all retired when its consumer ends, so no retained operation frame waits on a gate nobody releases. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import * as routing from "../../../../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withRetainedOperationsV1,withRetainedOperationV1} from "../../../../../../🧭️routing/📥️invocation/🏃️process/🪢️lifetime/🟦️.ts";
import {withCargoCompilerInputsV1,type CargoCompilerInputsRequestV1} from "../../../🟦️.ts";
import {CargoInputContinuationTransactionV1,retireInputOwnersV1} from "../../🟦️.ts";
import corpus from "./🔣️.json";
import schema from "./schema.json";

const oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));

async function observe(row:typeof corpus.cases[number]):Promise<boolean>{
 let settled=false;
 try{await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"component:retirement-law",maximumElapsedMilliseconds:30000},{fixture:"component-retirement"},Date.now()),async original=>{
  const admission=routing.createIssuedResourceControlV1(original,"component:admission",0),plan=new CargoInputContinuationTransactionV1(admission),inputs=new CargoInputContinuationTransactionV1(admission),failure=Error(row.name),request=(control:CargoCompilerInputsRequestV1["control"]):CargoCompilerInputsRequestV1=>({manifest:"/workspace/Cargo.toml",cwd:"/workspace",arguments:[],environment:{},control});
  const lifetime=withRetainedOperationsV1(admission,4,async(token,phase)=>{
   await plan.start(consume=>withRetainedOperationV1(token,phase,()=>withCargoCompilerInputsV1(request(phase),undefined,consume)),async()=>undefined);
   if(row.inputsFail)void inputs.start(()=>Promise.reject(failure),async()=>undefined).catch(()=>undefined);
   const owners=row.retire.map(name=>name==="plan"?plan:inputs);
   try{await retireInputOwnersV1(owners);}catch(error){if(!row.inputsFail||error!==failure)throw error;}
  });
  const outcome=await Promise.race([lifetime.then(()=>"settled",()=>"failed"),Bun.sleep(corpus.settleMilliseconds).then(()=>"parked")]);
  settled=outcome==="settled";
  await plan.close().catch(()=>undefined);await lifetime.catch(()=>undefined);
 });}catch(error){if(!row.inputsFail||!(error instanceof Error)||error.message!==row.name)throw error;}
 return settled;
}

test("every continuation transaction is retired so the retained frame of its owner settles",async()=>{
 expect(new Ajv({strict:true}).validate(schema,corpus)).toBe(true);
 const expected=spawnSync(testPythonV1()??"python3",["-I",oracle],{input:JSON.stringify(corpus),encoding:"utf8"});expect(expected.status,expected.stderr).toBe(0);
 const predicted=JSON.parse(expected.stdout) as boolean[];
 expect(predicted).toEqual(corpus.cases.map(row=>row.settles));
 for(const [index,row] of corpus.cases.entries())expect(await observe(row),row.name).toBe(predicted[index]!);
},60000);

test("the native build driver retires both continuation transactions on its consumer and failure paths",()=>{
 const source=readFileSync(fileURLToPath(new URL("../../../../🧩️component-pass/🟦️.ts",import.meta.url)),"utf8"),tree=ts.createSourceFile("driver.ts",source,ts.ScriptTarget.Latest,true),calls:string[]=[];
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&node.expression.getText(tree)==="retireInputOwnersV1")calls.push(node.arguments[0]!.getText(tree));ts.forEachChild(node,visit);};
 visit(tree);expect(calls).toEqual(["[inputContinuations,planContinuations]","[inputContinuations,planContinuations]","[inputContinuations,planContinuations]"]);
});
