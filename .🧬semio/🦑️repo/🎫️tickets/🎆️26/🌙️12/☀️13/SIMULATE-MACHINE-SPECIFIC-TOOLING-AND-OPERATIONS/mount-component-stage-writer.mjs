
import assert from "node:assert/strict";
const files = [
    [
        "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts",
        'stage.name==="describe"||stage.capacity==="cleanup"?stage:{...stage,run:context=>withIssuedResourceOperationV1(context.control,()=>withCompilerWorkspaceSharedWriteV1(store.storage,leaseDirectory,context.control,()=>stage.run(context)))}',
        'stage.name==="describe"||stage.capacity==="cleanup"?stage:{...stage,run:context=>withIssuedResourceOperationV1(context.control,()=>withCompilerWorkspaceStageWriteV1(store.storage,leaseDirectory,context.control,writer=>stage.run({...context,control:writer})))}',
    ],
    [
        "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts",
        '["stage","describe","model","transpile","optimize","browser"].includes(name)',
        '["stage","describe","model","transpile","optimize","browser","complete"].includes(name)',
    ],
    [
        "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🏃️jobs/🧪️stage-storage.test.ts",
        'const result=await runStub(root,{version:1,passes:[pass]},stubCargo(root),{stages:()=>[{name:"describe",capacity:"single",after:[],run:async()=>{events.push("describe");}}]});\n  expect(result.failed).toEqual([]);expect(result.staged).toEqual(["comp-a:release"]);expect(events).toEqual(["describe"]);',
        'const result=await runStub(root,{version:1,passes:[pass]},stubCargo(root),{stages:()=>[\n   {name:"describe",capacity:"single",after:[],run:async()=>{events.push("describe");}},\n   {name:"complete",capacity:"io",after:["describe"],run:async()=>{events.push("complete");}},\n  ]});\n  expect(result.failed).toEqual([]);expect(result.staged).toEqual(["comp-a:release"]);expect(events).toEqual(["describe","complete"]);',
    ],
];
const planned=[];
for(const [path,before,after] of files){
    const text=await Bun.file(path).text();
    assert.equal(text.split(before).length,2,path);
    planned.push({path,original:text,changed:text.replace(before,()=>after)});
}
if(Bun.argv.includes("--apply")){
    for(const {path,original,changed} of planned){
        assert.equal(await Bun.file(path).text(),original,path);
        await Bun.write(path,changed);
        console.log(path);
    }
}
console.log("Browser publication uses the existing stage writer and its active disk guard through completion.");
