import {strict as assert} from "node:assert";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {assertNativeCompilerDescriptorOrDeferV1,assertNativeCompilerSelectedDescriptorNamesV1,NativeCompilerForeignDescriptorErrorV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/📂️descriptors/🟦️.ts";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/";
const file=base+"🧹️pruning/🏪️budget/⚙️execution/🟦️.ts",source=readFileSync(file,"utf8"),tree=ts.createSourceFile(file,source,ts.ScriptTarget.Latest,true);
let callback:ts.ArrowFunction|undefined;
const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==="withNativeCompilerDescriptorWitnessesV1"){const last=node.arguments.at(-1);if(last&&ts.isArrowFunction(last))callback=last;}ts.forEachChild(node,visit);};visit(tree);
assert.ok(callback);
const code=ts.transpileModule("return "+callback.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const observation={status:0,signal:null,reason:"exit",stderr:"",stdout:"p10\nn/test/a\np20\nn/test/a/file\n"},guard={pid:10,paths:[],check(){}};
for(const mode of ["defer","strict","bad-mount","bad-census"]){
 let recensus=0,deletes=0;
 const options={deferPruneContention:mode!=="strict",wait:false,onCustodyHeld:()=>{recensus++;}},descriptorPlan={directories:["/test/a"],command:"lsof",args:[]},witnesses={check:async()=>{}};
 const ports={process:{platform:"darwin"},descriptorSchema:{definitions:{CompilerMountPolicy:{const:{command:"mount",args:[]}}}},capture:async(cmd:string)=>cmd==="mount"?{}:mode==="bad-census"?{...observation,status:1}:observation,assertNativeCompilerMountScopeV1:()=>{if(mode==="bad-mount")throw Error("bad mount");},assertNativeCompilerSelectedDescriptorNamesV1,assertNativeCompilerDescriptorOrDeferV1,writeFile:async()=>{},join:(...x:string[])=>x.join("/"),output:"/out",Buffer,guard,descriptorPlan,filesystemRoot:"/test",options,scan:async()=>{recensus++;return[]},plan:{units:[]},Map,writeFileSync:()=>{},mountScope:()=>{},deleteUnit:async()=>{deletes++;},root:"/test/a",control:{},policy:{maximumDeletionBytes:100},available:async()=>0,planned:{}};
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports));
 if(mode==="defer")assert.equal(await run(witnesses),undefined);
 else if(mode==="strict")await assert.rejects(run(witnesses),NativeCompilerForeignDescriptorErrorV1);
 else await assert.rejects(run(witnesses),mode==="bad-mount"?/bad mount/:/Complete compiler descriptor inventory required/);
 assert.equal(recensus,0);assert.equal(deletes,0);
}
console.log("actual retirement gate: deferred, strict, bad mount and bad census leave no delete/recensus");

const {Database}=await import("bun:sqlite"),db=new Database(":memory:"),capacityFile=base+"💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts",capSource=readFileSync(capacityFile,"utf8"),capTree=ts.createSourceFile(capacityFile,capSource,ts.ScriptTarget.Latest,true),fn=capTree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withCompilerInitialHeadroomV1");
assert.ok(fn);
const capCode=ts.transpileModule(fn.getText(capTree).replace("export function","function"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
try{for(const after of [80,120]){
 let reads=0,rechecked=0,effects=0;
 const ports={admitCompilerHeadroomV1:async(_image:unknown,_control:unknown,_required:unknown,_request:unknown,attempt:Function)=>{const result=await attempt();if(!result.admitted)throw Error("headroom refused");return result.value;},withCompilerWriterCustodyV1:async(_image:unknown,_dir:unknown,control:unknown,_request:unknown,body:Function)=>body(control),nativeStatfsV1:async()=>({bavail:BigInt(++reads===1?80:after),bsize:1n}),checkResourceLeaseControl:()=>{},compilerHeadroomAdmittedV1:({availableBytes,requiredBytes}:{availableBytes:number;requiredBytes:number})=>availableBytes>=requiredBytes};
 const run=new Function(...Object.keys(ports),capCode+";return withCompilerInitialHeadroomV1;")(...Object.values(ports));
 const task=run({root:"/image",recheck:async()=>{rechecked++;}},"/leases",{},100,{version:1,wait:false},async()=>{effects++;return "done";},async()=>{});
 if(after<100)await assert.rejects(task,/headroom refused/);else assert.equal(await task,"done");
 assert.equal(reads,2);assert.equal(rechecked,1);assert.equal(effects,db.query("select ? >= 100").values(after)[0]![0]);
}}finally{db.close();}
console.log("actual headroom admission remeasures after deferred recovery and admits only sufficient bytes");
