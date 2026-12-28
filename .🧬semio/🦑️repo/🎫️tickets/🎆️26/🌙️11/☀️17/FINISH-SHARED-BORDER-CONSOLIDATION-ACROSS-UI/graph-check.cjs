const setup=require("node:fs").readFileSync(require("node:path").join(__dirname,"controls-check.cjs"),"utf8").split("const {med,ic")[0];
Function("require",setup+"("+check.toString()+")()")(require);
function check(){
const dir="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🎛️operator-inputs";
const fixture=JSON.parse(fs.readFileSync(dir+"/🧫️fixtures/🔣️.json"));
const ports={"../../../📂️editor-files/🟦️.ts":load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📂️editor-files/🟦️.ts",{"../⚛️react-port/🟦️.ts":React}),"../../../⚛️react-port/🟦️.ts":React,"@semio-tech/ui-react":rows,"../🟦️.ts":{operatorInputPress:()=>null,OPERATOR_INPUT_FILE_LIMIT:512}};
const {operatorControlPlacement,OperatorInputEditors}=load(dir+"/🖱️editors/🟦️.tsx",ports);
for(const {expected,...bounds} of fixture.placement)assert.deepEqual(operatorControlPlacement(bounds,bounds),expected);
const labels={edit:"{{name}}",apply:"Apply",reset:"Reset"};
const editors=["number","file"].map(kind=>({left:10,top:10,height:18,width:50,kind,key:kind,name:kind,port:kind,nodeId:"n",choices:[],accept:[],value:null}));
const changes=[];
const view=render(React.createElement(OperatorInputEditors,{editors,labels,size:fixture.size,onSet:(...args)=>changes.push(args)}));
const trigger=view.getByRole("button",{name:"number"});
for(const {composing,open} of fixture.dismiss){
 if(!view.queryByRole("textbox"))fireEvent.click(trigger);
 const field=view.getByRole("textbox");
 fireEvent.keyDown(field,{key:"Escape",isComposing:composing});
 assert.equal(trigger.getAttribute("aria-expanded"),String(open));
 assert.ok(document.activeElement===(open?field:trigger));
 assert.ok(field.closest("form").hasAttribute("data-shared-border-cells"));
}
const reads=[];
global.FileReader=class{readAsDataURL(){reads.push(this)}abort(){this.aborted=true}};
fireEvent.click(view.getByRole("button",{name:"file"}));
const input=view.getByLabelText("file",{selector:"input"});
for(let i=0;i<2;i++)fireEvent.change(input,{target:{files:[{size:42}]}});
fireEvent.click(trigger);
for(const read of reads){assert.ok(read.aborted);read.onload?.()}
assert.equal(reads.length,2);
assert.deepEqual(changes,[]);
assert.ok(view.getByRole("textbox"));
view.unmount();
for(const {selections,dismiss,aborts,writes} of fixture.fileReads){
 reads.length=0;
 const values=[];
 const v=render(React.createElement(OperatorInputEditors,{editors:[editors[1]],labels,size:fixture.size,onSet:(_,port,val)=>values.push(val)}));
 fireEvent.click(v.getByRole("button"));
 const field=v.getByLabelText("file",{selector:"input"});
 for(const name of selections){
  fireEvent.change(field,{target:{files:[{size:1}]}});
  reads.at(-1).result=name;
 }
 if(dismiss)fireEvent.keyDown(field,{key:"Escape"});
 assert.equal(reads.filter(r=>r.aborted).length,aborts);
 act(()=>{for(const r of reads)r.onload()});
 assert.deepEqual(values,writes?[selections.at(-1)]:[]);
 v.unmount();
}
const source=fs.readFileSync(dir+"/🧪️tests/🟦️.test.tsx","utf8");
assert.equal(ts.transpileModule(source,{fileName:"test.tsx",compilerOptions:{jsx:ts.JsxEmit.ReactJSX},reportDiagnostics:true}).diagnostics.length,0);
const context=React.createContext(null);
const {GraphEmptyHint}=load(dir+"/../🫥️empty-hint/🟦️.tsx",{
 "../../⚛️react-port/🟦️.ts":React,"@semio-tech/ui-react":rows,
 "../../🈳️empty-state/🟦️.tsx":{SurfaceStartsContextV1:context},
 "../🧩️extension-texts/🟦️.ts":{catalogueText:x=>x},
 "./🗣️labels/🔣️.json":{default:{message:"Start",example:"Example",search:"Search"},message:"Start",example:"Example",search:"Search"}
});
const actions=[];
const hint=render(React.createElement(context.Provider,{value:{examples:[{id:"a"}],loadExample:id=>actions.push(id)}},React.createElement(GraphEmptyHint,{language:"en",onSearch:()=>actions.push("find")})));
for(const button of hint.getAllByRole("button")){
 assert.ok(button.matches("[data-shared-border-cells] > [data-shared-border-cell]"));
 fireEvent.click(button);
}
assert.deepEqual(actions,["find","a"]);
console.log("graph dismissal, focus, shared row, replacement and cancellation passed");
}
