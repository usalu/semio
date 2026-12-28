const fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict");
const [src,testFile,data]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏸️held-command/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/⏸️held-command/🟦️.test.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/⏸️held-command/owners.json"];
function run(path,ports){
 const api={};
 Function("exports","require",ts.transpileModule(fs.readFileSync(path,"utf8"),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext}}).outputText)(api,key=>ports[key]);
 return api;
}
const ports={"bun:test":{test:(name,test)=>{test();console.log(name,"passed")},expect:value=>({toEqual:expected=>assert.deepEqual(value,expected)})},"./owners.json":{default:JSON.parse(fs.readFileSync(data,"utf8"))},"../../⏸️held-command/🟦️.ts":run(src)};
run(testFile,ports);
