const fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict"),Ajv=require("ajv");
const [src,schema,fixture,actions]=["🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/🟦️.ts", "🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/🧬️schema/🔣️.json", "🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/🧪️tests/🧫️fixtures/🔣️.json", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧾️row-actions/🟦️.tsx"];
const read=p=>fs.readFileSync(p,"utf8"),load=code=>ts.transpileModule(code,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext}}).outputText;
const api={};
Function("exports",load(read(src)))(api);
const ast=ts.createSourceFile(actions,read(actions),ts.ScriptTarget.Latest);
const run=Function("mergeSweptArgs","currentRowAction",load(ast.statements.find(n=>n.name?.text==="dispatchSweptRowActions").getText(ast))+";return dispatchSweptRowActions");
const data=JSON.parse(read(fixture)),valid=new Ajv({strict:false}).compile(JSON.parse(read(schema)));
const merge=require("lodash/mergeWith"),uniq=require("lodash/uniq");
function invoke(rows,members){
 const sent=[];
 const context={store:{getNodeSnapshot:id=>rows[id-1]?{key:String(id)}:null,buildIntent:(_,binding)=>binding.args},onIntent:value=>sent.push(value)};
 run(api.mergeSweptArgs,id=>({record:{},target:{scope:"local",version:1},action:{verb:"show"},binding:{args:rows[id-1]}}))(members,context,"local","show",1);
 return sent;
}
for(const c of data.cases){
 assert(valid(c));
 assert.deepEqual(api.mergeSweptArgs(c.rows),c.merged);
 if(c.merged!==null)assert.deepEqual(c.rows.reduce((out,r)=>merge(out,r,(a,b)=>Array.isArray(a)?uniq([...a,...b]):undefined),{}),c.merged);
 assert.deepEqual(invoke(c.rows,c.rows.map((_,i)=>(i+1)+"/0")),c.merged===null?[]:[c.merged],c.name);
}
assert.equal(invoke(data.stale.current.map(id=>({ids:[id]})),data.stale.original).length,data.stale.dispatches);
console.log("Passed",data.cases.length,"sweep vectors and stale membership");
