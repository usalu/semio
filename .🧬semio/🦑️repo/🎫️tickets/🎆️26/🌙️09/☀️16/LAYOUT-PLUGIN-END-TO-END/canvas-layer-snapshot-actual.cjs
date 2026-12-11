const assert=require("node:assert/strict"),fs=require("fs"),ts=require("typescript");
const [file,fixture]=process.argv.slice(2);
const tree=ts.createSourceFile(file,fs.readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true);
const owner=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.members.some(member=>member.name?.text==="parseLayers"));
const members=["layerSnapshot","layersJson","parseLayers"].map(name=>owner.members.find(member=>member.name?.text===name)?.getText(tree)).filter(Boolean);
const text="class CanvasScene {constructor(read){this.readLayersJson=read;}"+members.join("\n")+"}";
const code=ts.transpileModule(text,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
for(const scenario of JSON.parse(fs.readFileSync(fixture,"utf8"))){
 let parses=0,source="";
 const parseSpy={parse(value){parses++;return JSON.parse(value);}};
 const CanvasScene=new Function("JSON",code+"\nreturn CanvasScene;")(parseSpy);
 const scene=new CanvasScene(()=>source);
 const result=scenario.sources.map(value=>{source=value;return scene.parseLayers();});
 console.log(scenario.name,"parses",parses);
 assert.deepEqual(result,scenario.records,scenario.name);
 assert.equal(parses,scenario.parses,scenario.name);
}
