const fs=require("fs"),path=require("path"),ts=require("typescript"),assert=require("node:assert/strict");
const tests=[],ports={"@semio-tech/ui-react":require("three"),"three":require("three"),"bun:test":{test:(n,f)=>tests.push([n,f]),expect:v=>({
 toBe:w=>assert.equal(v,w),toBeUndefined:()=>assert.equal(v,undefined),toEqual:w=>assert.deepEqual(v,w),
 toBeCloseTo:(w,d=2)=>assert(Math.abs(v-w)<0.5*10**(-d),v+" vs "+w),toBeLessThan:w=>assert(v<w,v+" >= "+w)
})}};
globalThis.ProgressEvent=class extends Event{constructor(type,props){super(type);Object.assign(this,props)}};
function load(p){
 if(p in ports)return ports[p];
 if(!fs.existsSync(p))throw Error(p);
 if(p.endsWith(".json"))return {default:JSON.parse(fs.readFileSync(p,"utf8"))};
 const api=ports[p]={};
 const js=ts.transpileModule(fs.readFileSync(p,"utf8"),{fileName:p,compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS,jsx:ts.JsxEmit.ReactJSX}}).outputText;
 Function("require","exports",js)(key=>load(key.startsWith(".")?path.resolve(path.dirname(p),key):key),api);
 return api;
}
async function run(){
 const loader="three/examples/jsm/loaders/GLTFLoader.js";
 ports[loader]=await import(loader);
 load(path.resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🧪️tests/🎭️stage/🟦️.test.ts"));
 for(const [name,fn] of tests){try{await fn();console.log("Passed",name)}catch(e){process.exitCode=1;console.log("Failed",name,e.message.slice(0,128))}}
}
run().catch(e=>{process.exitCode=1;console.log(e.message.slice(0,215))});
