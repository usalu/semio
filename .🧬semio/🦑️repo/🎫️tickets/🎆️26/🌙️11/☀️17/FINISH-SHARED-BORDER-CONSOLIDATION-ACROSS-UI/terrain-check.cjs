const fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict"),path=require("node:path");
const dom=new (require("jsdom").JSDOM)("<!doctype html><body></body>",{pretendToBeVisual:true});
for(const key of ["window","document","Node","Element","HTMLElement","MutationObserver","getComputedStyle","KeyboardEvent","requestAnimationFrame","cancelAnimationFrame"])globalThis[key]=dom.window[key];
const React=require("react"),{render,fireEvent,act,within}=require("@testing-library/react");
function load(file,ports){
 const code=ts.transpileModule(fs.readFileSync(file,"utf8"),{fileName:file,compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText;
 const exports={};
 Function("require","exports",code)(id=>ports[id]??require(id),exports);
 return exports;
}
const dir=path.dirname(process.env.terrain);
const model=load(path.join(dir,"../🟦️.ts"),{"../👆️pointer/🟦️.ts":{}});
const rows=load(process.env.sb,{"../🌈️Surface/🟦️.tsx":{},"../../🔨️modules/🏷️class-name-composition/🟦️.ts":load(process.env.ui+"/🔨️modules/🏷️class-name-composition/🟦️.ts",{}),"../🗂️WindowChrome/shared-border.ts":{useSharedBorderFrameRef:ref=>node=>{if(ref)ref.current=node}}});
const {WorldTerrainMeasurePanel:Panel}=load(process.env.terrain,{"../../../⌨️editor-input/🟦️.ts":load(path.join(dir,"../../../⌨️editor-input/🟦️.ts"),{}),"../../../⚛️react-port/🟦️.ts":React,"../🟦️.ts":model,"@semio-tech/ui-react":rows});
const fixture=JSON.parse(fs.readFileSync(path.join(dir,"../🧪️tests/🔣️.json")));
const layout=JSON.parse(fs.readFileSync(process.env.tl));
for(const row of layout.escape){
 const stores={left:model.createTerrainMeasureStore(),right:model.createTerrainMeasureStore()};
 const view=render(React.createElement(React.Fragment,null,...Object.entries(stores).map(([id,store])=>React.createElement("div",{key:id,id,"data-active":id===row.active,"data-slot":"window"},React.createElement(Panel,{store,terrainJson:JSON.stringify({elevationGrid:fixture.grid}),locale:id==="left"?"en":"de"})))));
 const panel=view.container.querySelector('[data-slot="terrain-measure"]');
 assert(panel.hasAttribute("data-shared-border-frame"));
 const body=panel.querySelector('[data-slot="terrain-measure-body"]');
 assert(body.classList.contains(layout.scroll)&&body.classList.contains(layout.overscroll));
 assert.equal(body.querySelectorAll("form [data-shared-border-cell] input").length,layout.coordinateFields);
 assert.equal(body.querySelector("form").closest("details").open,!layout.collapsed);
 const query=within(panel);
 fireEvent.click(body.querySelector("form").closest("details").querySelector("summary"));
 fireEvent.click(query.getByRole("button",{name:"Measure"}));
 assert(query.getByRole("alert").textContent);
 assert.equal(body.querySelectorAll("input[aria-invalid=true]").length,4);
 for(const [name,value] of [["Latitude A","50,51"],["Longitude A","5.5"],["Latitude B","50.51"],["Longitude B","5.52"]])fireEvent.change(query.getByLabelText(name),{target:{value}});
 fireEvent.click(query.getByRole("button",{name:"Measure"}));
 assert.equal(query.getByRole("alert").textContent,"");
 assert.equal(body.querySelectorAll("tbody tr").length,11);
 assert.equal(body.querySelectorAll("dl > [data-shared-border-cell]").length,layout.coveredRows);
 assert.deepEqual(stores.left.get().to,[5.52,50.51]);
 act(()=>stores.right.pick(fixture.lines[1].from));
 fireEvent.keyDown(row.origin?view.container.querySelector("#"+row.origin+" input"):window,{key:"Escape"});
 for(const [id,store] of Object.entries(stores))assert.equal(store.get().from!==null,id===row.retained);
 view.unmount();
}
console.log("Passed framed terrain panel structure, decimal coordinates, fold and local Escape");
