import {test,expect} from "bun:test";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import vectors from "./capture-order.json";

test("each contained live capture attempt prepares its current Cargo lock first",async()=>{
 const source=ts.createSourceFile("hub.ts",readFileSync(new URL("../../🏃️execution/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="withBuiltLocalHubHostV1");
 if(!fn)throw Error("Hub owner absent");
 const calls:ts.CallExpression[]=[];const visit=(node:ts.Node)=>{if(ts.isCallExpression(node))calls.push(node);ts.forEachChild(node,visit);};visit(fn);
 const named=(name:string)=>calls.find(call=>call.expression.getText(source)===name);
 const retry=named("retryOnConcurrentEditV1"),contained=named("withContainedIssuedResourceControlV1"),prepare=named("withRepositoryCargoPreparationV1"),lease=named("acquireQueuedResourceLease"),capture=named("captureCheckoutSnapshotV1");
 for(const call of [retry,contained,prepare,lease,capture])expect(call).toBeDefined();
 const inside=(inner:ts.Node,outer:ts.Node)=>inner.pos>outer.pos&&inner.end<outer.end;
 expect(inside(contained!,retry!)).toBe(true);for(const call of [prepare!,lease!,capture!])expect(inside(call,contained!)).toBe(true);
 expect(prepare!.end).toBeLessThan(lease!.pos);expect(lease!.end).toBeLessThan(capture!.pos);
 const code=ts.transpileModule("return "+retry!.getText(source),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:");
 for(const row of vectors.cases){
  const trace:string[]=[],captured:string[]=[];let current="",number=0;
  const change=Error("source changed"),control={signal:{}};
  const ports={workspace:"workspace",manifest:"manifest",storage:{leaseDirectory:"lease"},invocation:{},phaseControl:control,environment:{},serving:false,process:{stderr:{write:()=>{}}},randomBytes:()=>({toString:()=>"owner"}),checkResourceLeaseControl:()=>{},
   retryOnConcurrentEditV1:async(_:string,body:()=>Promise<unknown>)=>{for(let i=0;i<row.locks.length;i++){number=i;current=row.locks[i]!;try{return await body();}catch(error){if(error!==change||i===row.locks.length-1)throw error;}}},
   withContainedIssuedResourceControlV1:async(_:unknown,body:(control:unknown)=>Promise<unknown>)=>{trace.push("contained");try{return{status:"ok",value:await body(control)};}catch(error){return{status:"failed",error};}},
   withRepositoryCargoPreparationV1:async(_:unknown,_root:unknown,_inv:unknown,actual:unknown,_env:unknown,body:(env:unknown,phase:unknown)=>Promise<void>)=>{expect(actual).toBe(control);trace.push("prepare");await body({}, {leaseControl:control});},
   prepareCargoWorkspaceInvocation:async()=>{if(current==="stale")current="current";},
   acquireQueuedResourceLease:async()=>{trace.push("lease");return{release:()=>trace.push("release")};},
   captureCheckoutSnapshotV1:async()=>{trace.push("capture");captured.push(current);return{root:"snapshot"};},
   build:async()=>{trace.push("build");if(number===0)throw change;return "built";},
   concurrentEditErrorOfV1:(error:unknown)=>error===change?{reason:"bytes",path:"manifest",message:"changed"}:undefined,
   concurrentEditV1:()=>change};
  const run=new Function(...Object.keys(ports),code)(...Object.values(ports));
  expect(await run).toBe("built");
  const oracle=row.locks.map(lock=>db.query("select case when ? = 'stale' then 'current' else ? end").values(lock,lock)[0]![0]);
  expect(captured).toEqual(oracle);expect(captured).toEqual(row.captures);
  expect(trace).toEqual(row.locks.flatMap(()=>["contained","prepare","lease","capture","release","build"]));
 }
 db.close();
});
