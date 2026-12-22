import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json";
import schema from "./🧬️.json";

test("component compiler checkout follows the issued owner in both child routes",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const owner=await readFile(new URL("../../../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts",import.meta.url),"utf8");
 const ownerTree=ts.createSourceFile("owner.ts",owner,ts.ScriptTarget.Latest,true),resolver=ownerTree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="componentCompilerWorkspaceV1");
 expect(resolver).toBeDefined();
 const code=ts.transpileModule(resolver!.getText(ownerTree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:");
 try{
  for(const row of cases.cases){
   const oracle=db.query("SELECT ($requested = $issued) AND $live AS accepted").get({$requested:row.requested,$issued:row.issued,$live:row.live?1:0}) as {accepted:number};
   expect(Boolean(oracle.accepted)).toBe(row.accepted);
   const resolve=Function("requireIssuedResourceControlInvocationV1","readNativeCallerAuthorityV1","sameCallerCheckoutV1",code+";return componentCompilerWorkspaceV1;")(()=>{if(!row.live)throw Error("unissued");},()=>({original:{root:row.issued}}),(actual:{root:string},requested:string)=>actual.root===requested);
   if(row.accepted)expect(resolve({}, {},row.requested)).toBe(row.requested);else expect(()=>resolve({}, {},row.requested)).toThrow();
  }
  const source=await readFile(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("driver.ts",source,ts.ScriptTarget.Latest,true),calls:ts.CallExpression[]=[];
  const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&node.expression.getText(tree)==="compilerWrapperEnvironmentV1")calls.push(node);ts.forEachChild(node,visit);};visit(tree);
  expect(calls).toHaveLength(2);for(const call of calls)expect(call.arguments[3]?.getText(tree)).toBe("options.compilerWorkspace?.()");
  const ownerResolvers:ts.PropertyAssignment[]=[];const locate=(node:ts.Node)=>{if(ts.isPropertyAssignment(node)&&node.name.getText(ownerTree)==="compilerWorkspace")ownerResolvers.push(node);ts.forEachChild(node,locate);};locate(ownerTree);expect(ownerResolvers).toHaveLength(1);expect(ownerResolvers[0]!.initializer.getText(ownerTree)).toBe("()=>componentCompilerWorkspaceV1(options.invocation,options.control,repoRoot)");
 }finally{db.close();}
});
