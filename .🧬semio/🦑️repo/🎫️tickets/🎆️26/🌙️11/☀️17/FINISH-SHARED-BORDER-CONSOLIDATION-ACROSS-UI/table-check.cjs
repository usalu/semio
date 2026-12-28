const setup=require("node:fs").readFileSync(require("node:path").join(__dirname,"controls-check.cjs"),"utf8").split("const {med,ic")[0];
Function("require",setup+"("+check.toString()+")()")(require);
function check(){
Object.assign(global,{HTMLInputElement:window.HTMLInputElement,HTMLTextAreaElement:window.HTMLTextAreaElement});
const pathTree="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx",source=fs.readFileSync(pathTree,"utf8");
const cases=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/📊️table-picks/keys.json"));
const input=load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts",{});
const code=source.slice(source.indexOf("const onRowKeyDown"),source.indexOf("const cellClass",source.indexOf("const onRowKeyDown")));
const width=Number(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts","utf8").match(/const TABLE_COLUMN_WINDOW_WIDTH_PX = (\d+)/)[1]);
const {tableWindowColumnTemplate,tableWindowRowPx}=load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/🟦️.ts",{"../🪟️tree-windows/🟦️.ts":{TABLE_COLUMN_WINDOW_WIDTH_PX:width}});
const columns=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/📊️table-picks/columns.json"));
const css=require("postcss");
for(const c of columns){
 assert.equal(tableWindowRowPx(c.standard,c.coarse),c.pitch);
 const template=tableWindowColumnTemplate(c.columns,c.actions,c.leading,c.trailing,c.pitch,c.frozen);
 const expected=c.tracks.map(v=>v==="fill"?"minmax(192px, 1fr)":v==="actions"?(c.actions*c.pitch)+"px":"minmax("+v+"px, "+v+"px)").join(" ");
 assert.equal(css.parse("a{grid-template-columns:"+template+"}").first.first.value,expected);
}
console.log("Passed",columns.length,"table track cases");
const failures=[];
for(const row of cases){
 let moved=false;
 const env={...input,keyboardEnd:null,scrollRef:{current:null},tableInlineSignV1:()=>1,pickable:true,total:4,columnTotal:4,tableWindowStepCellV1:()=>({row:2,column:1}),cellAt:()=>({id:"B3"}),publishKeyboardPick:()=>{},moveCell:()=>moved=true,pendingPickRef:{current:null}};
 const onKey=Function(...Object.keys(env),ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText+";return onRowKeyDown")(...Object.values(env));
 const h=React.createElement;
 const view=render(h("div",{onKeyDown:e=>onKey(e,{},1)},h("div",{role:"gridcell","data-table-column-index":"1"},h(row.tag,{"data-testid":"target",role:row.role,type:row.type,onKeyDown:e=>{if(row.handled)e.preventDefault()}}))));
 const target=view.getByTestId("target");
 if(row.dirty) target.setAttribute("data-draft-dirty","true");
 if(row.selected){target.value="draft";target.select();}
 fireEvent.keyDown(target,{key:row.key,isComposing:row.composing});
 if(moved!==row.move)failures.push(row);
 view.unmount();
}
assert.deepEqual(failures,[]);
console.log("Table input ownership passed",cases.length);
}
