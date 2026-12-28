const fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict");
const [src,spec,fixture]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/✏️drawing-planes/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/✏️drawing-planes/🧪️alpha/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/✏️drawing-planes/🧪️alpha/🔣️.json"];
const read=p=>fs.readFileSync(p,"utf8"),load=code=>ts.transpileModule(code,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext}}).outputText;
const ast=ts.createSourceFile(src,read(src),ts.ScriptTarget.Latest);
const api={};
Function("exports",load(ast.statements.find(n=>n.name?.text==="worldDrawingAlphaHitV1").getText(ast)))(api);
const ports={"bun:test":{expect:a=>({toBe:b=>assert.equal(a,b)}),test:(name,run)=>{run();console.log("Passed",name)}},"../🟦️.ts":api,"./🔣️.json":{default:JSON.parse(read(fixture))}};
Function("require","exports",load(read(spec)))(id=>ports[id]??require(id),{});
