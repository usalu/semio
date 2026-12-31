import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import ts from "typescript";
import vectors from "./bim-native-image-reopen.vectors.json";

const path=new URL("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts",import.meta.url);
const source=ts.createSourceFile("image.ts",readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);
const entry=source.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="openPersistentNativeImageBodyV1");
if(!entry)throw Error("Expected production native image opener");
const operations:ts.CallExpression[]=[];
function visit(node:ts.Node):void{
  if(ts.isCallExpression(node)&&node.expression.getText(source)==="withIssuedResourceOperationV1")operations.push(node);
  ts.forEachChild(node,visit);
}
visit(entry);
if(operations.length!==1)throw Error("Expected one native image admission callback");
const callback=ts.transpileModule("const open="+operations[0]!.arguments[1]!.getText(source),{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;

for(const vector of vectors)test("native image admission isolates retained "+Object.values(vector).join(" "),async()=>{
  using database=new Database(":memory:");
  const oracle=database.query("select not (?1='unresolved' and ?2='/owned' and ?3='/leases' and ?4) as queued")
    .get(vector.stage,vector.directory,vector.leases,Number(vector.held)) as {queued:number};
  expect(Boolean(oracle.queued)).toBe(vector.queued);
  const control={},options={directory:"/owned",leaseDirectory:"/leases",control},receiver={stage:"reserved",options};
  const reason=Error("image cleanup could not be verified"),guard={release:()=>{throw Error("Do not release the retained guard");}};
  const prior={stage:vector.stage,guard:vector.held?guard:undefined,options:{directory:vector.directory,leaseDirectory:vector.leases},preparation:{failures:[reason]}};
  const persistentReceivers=new Set([receiver,prior]),queued=Error("queued fixture marker");
  const ports={receiver,options,directory:"/owned",existingOnly:undefined,workControl:control,preparationControl:undefined,
    persistentReceivers,holdsExclusiveInTaskV1:()=>false,persistentGuard:async()=>{throw queued;}};
  const execute=new Function(...Object.keys(ports),callback+";return open;")(...Object.values(ports));
  const result=await execute().catch((error:Error)=>error);
  if(vector.queued)expect(result).toBe(queued);
  else{
    expect(result.message).toMatch(/unresolved native image/i);
    expect(result.cause).toBe(reason);
    expect(prior.guard).toBe(guard);
    expect(persistentReceivers.has(prior)).toBe(true);
  }
});
