const setup=require("node:fs").readFileSync(require("node:path").join(__dirname,"controls-check.cjs"),"utf8").split("const {med,ic")[0];
Function("require",setup+"("+check.toString()+")()")(require);
function check(){
const ui=process.env.ui;
const cases=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/documents.json"));
const cn=load(ui+"/🔨️modules/🏷️class-name-composition/🟦️.ts",{});
const disclosures=load(ui+"/🧱️elements/↕️Collapsible/🟦️.tsx",{
  "../../🔨️modules/🏷️class-name-composition/🟦️.ts":cn,
  "../../🔨️modules/🏷️class-name-composition/🪆️slot/🟦️.tsx":{},
  "../../🔨️modules/🖱️interaction-presentation/🟦️.ts":{}
});
const h=React.createElement;
const dir="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost";
for(const file of [dir+"/🟦️.tsx",dir+"/🗃️palette/🟦️.tsx","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/documents.test.tsx"]){
 const source=ts.createSourceFile(file,fs.readFileSync(file,"utf8"),ts.ScriptTarget.Latest);
 assert.deepEqual(source.parseDiagnostics.map(d=>d.messageText),[]);
}
const treePath="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx";
const tree=fs.readFileSync(treePath,"utf8");
const {containerIsRow}=load(treePath,{},tree.slice(tree.indexOf("const FRAMED_CONTROL_TYPES"),tree.indexOf("function Field",tree.indexOf("function childIsFramed"))>0?tree.indexOf("function Field",tree.indexOf("function childIsFramed")):tree.indexOf("}",tree.indexOf("return component.type === \"table\""))+1));
for(const {role,child,row} of cases.frames){
 const state={nodes:new Map([[1,{component:{type:child}}]])};
 assert.equal(containerIsRow(state,{component:{type:"container",role},children:[1],layout:{kind:"stack"}}),row,role+" "+child);
}
console.log("Passed",cases.frames.length,"document frame cases");
const model=load(dir+"/🧭️model/🟦️.ts",{});
for(const row of cases.keys)assert.equal(model.blockListKeyIntentV1(row)??null,row.intent);
console.log("Passed",cases.keys.length,"block list keys");
for(const surface of [true,false]){
 const uiPort={...rows,...disclosures,...cn,Icon:()=>h("svg"),DragHandle:()=>h("button",{"aria-label":"Drag"}),useUiDriverDragSurface:()=>surface,useNativeDragArm:()=>({armed:false})};
 const {BlockPalette}=load(dir+"/🗃️palette/🟦️.tsx",{"@semio-tech/ui-react":uiPort,"../../⚛️react-port/🟦️.ts":React});
 const adds=[];
 const element=(targetStepId,palette=cases.palette)=>h(BlockPalette,{palette,targetStepId,onAdd:(...args)=>adds.push(args)});
 const view=render(element());
 const button=name=>view.getByRole("button",{name});
 const toggle=button(cases.fold);
 assert.equal(toggle.getAttribute("aria-expanded"),"true");
 fireEvent.click(toggle);
 assert.equal(toggle.getAttribute("aria-expanded"),"false");
 assert.equal(document.getElementById(toggle.getAttribute("aria-controls")).hidden,true);
 assert.equal(view.queryByRole("button",{name:"Short text"}),null);
 assert(button(cases.visible[0]).disabled);
 view.rerender(element(cases.add[0]));
 for(const label of cases.visible)assert(!button(label).disabled);
 fireEvent.click(button(cases.visible[0]));
 assert.deepEqual(adds,[cases.add]);
 fireEvent.click(toggle);
 assert(button("Short text"));
 const transfers=[];
 fireEvent.dragStart(button("Short text").parentNode,{dataTransfer:{setData:(...args)=>transfers.push(args)}});
 assert.deepEqual(transfers,[["application/x-semio-block-list-block-kind","short"]]);
 assert.deepEqual(adds,[cases.add]);
 view.rerender(element(undefined,[]));
 assert.equal(view.container.childElementCount,0);
 view.unmount();
 console.log("Passed grouped and ungrouped palette, folding, focus targets, drag payload, empty palette. Drag surface",surface);
}
}
