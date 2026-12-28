const fs=require("fs"),path=require("path"),ts=require("typescript"),assert=require("node:assert/strict");
const [test,packs,channel,frames,settle]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️contributions-push/🟦️.ts", "🧰️framework/🔨️modules/🎁️packs/🟦️.ts", "🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔁️turn-settle/🟦️.ts"].map(p=>path.resolve(p));
const cases=[],ports={vitest:{describe:(_,f)=>f(),it:(name,f)=>cases.push([name,f]),expect:v=>({
 toBe:w=>assert.equal(v,w),toEqual:w=>assert.deepEqual(v,w),toBeUndefined:()=>assert.equal(v,undefined),
 toBeGreaterThan:w=>assert(v>w),toBeLessThan:w=>assert(v<w),toMatchObject:w=>{for(const [k,value] of Object.entries(w))assert.deepEqual(v[k],value)},
 not:{toBe:w=>assert.notEqual(v,w),toHaveProperty:k=>assert(!Object.hasOwn(v,k))}
})}};
const read=p=>fs.readFileSync(p,"utf8");
function load(p){
 if(p in ports)return ports[p];
 if(!fs.existsSync(p))return {};
 if(p.endsWith(".json"))return {default:JSON.parse(read(p))};
 const api=ports[p]={};let source=read(p);
 if(source.includes("import.meta.vitest"))source=ts.createSourceFile(p,source,ts.ScriptTarget.Latest,true).statements.filter(n=>!ts.isIfStatement(n)||!n.expression.getText().includes("import.meta.vitest")).map(n=>n.getText()).join("\n");
 if(p===settle)source=ts.createSourceFile(p,source,ts.ScriptTarget.Latest,true).statements.find(n=>n.name?.text==="commandIngressLaneForActionV1").getText();
 const js=ts.transpileModule(source,{fileName:p,compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText;
 Function("require","exports",js)(key=>load(key.startsWith(".")?path.resolve(path.dirname(p),key):key),api);
 return api;
}
ports["@semio-tech/framework"]=load(path.resolve("🧰️framework/🔨️modules/🎠️kernel/🚨️fault/🟦️.ts"));
ports["@semio-tech/framework/packs"]=load(packs);
ports["@semio-tech/framework/app-channel"]=load(channel);
load(test);
(async()=>{
 for(const [name,f] of cases){
  try{await f()}catch(e){process.exitCode=1;console.log(name,e.message.slice(0,200))}
 }
 console.log("Ran",cases.length,"catalog cases");
})();
