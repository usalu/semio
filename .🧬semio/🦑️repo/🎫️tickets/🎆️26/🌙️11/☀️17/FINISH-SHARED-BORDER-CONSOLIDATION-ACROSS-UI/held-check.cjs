const setup=require("node:fs").readFileSync(require("node:path").join(__dirname,"controls-check.cjs"),"utf8").split("const {med,ic")[0];
Function("require",setup+"("+check.toString()+")()")(require);
async function check(){
for(const name of ["HTMLInputElement","HTMLTextAreaElement","HTMLButtonElement","InputEvent","MouseEvent"])global[name]=window[name];
const order=load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🟦️.ts",{});
const replay=load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📣️replay-refusal/🟦️.ts",{"./🔣️.json":{default:JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📣️replay-refusal/🔣️.json","utf8"))}});
const hook=load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/⚛️use/🟦️.ts",{"../../🏛️ShellHost/📣️replay-refusal/🟦️.ts":replay,"../../⚛️react-port/🟦️.ts":React,"../🟦️.ts":order,"../../🏛️ShellHost/🍞️transient-notice/📣️port/🟦️.ts":{TransientNoticePortContext:React.createContext(null)}});
const scope=load(process.env.ui+"/🧱️elements/🐚️ShellScope/🟦️.tsx",{
 "@semio-tech/framework-transient":{ephemeralBox:(_,current)=>({current}),ephemeralSet:()=>new Set()},
 "../../🔨️modules/🗄️storage-port/🟦️.ts":{},"../../🌐️i18n/🟦️.ts":{},"../📚️I18n/⚛️context/🟦️.ts":{}
});
const held=load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚦️held-controls/🟦️.ts",{"@semio-tech/ui-react":scope,"../../⚛️react-port/🟦️.ts":React,"../../🚦️input-order/🟦️.ts":order,"../../🚦️input-order/⚛️use/🟦️.ts":hook,"../../⌨️editor-input/🟦️.ts":load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts",{})});
const cases=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/held-controls.json"));
const errors=[];
for(const row of cases){
 const barrier=order.createInputBarrierV1();
 function Host(){
  const root=React.useRef(null);
  held.useShellHeldControlsV1(root,"en",()=>{},barrier);
  return React.createElement("div",{ref:root},["left","right"].map(id=>React.createElement("div",{key:id,id,"data-slot":"window"},React.createElement("input"))));
 }
 const view=render(React.createElement(Host));
 const [left,right]=view.container.querySelectorAll("input");
 let resolve;
 const command=new Promise(done=>resolve=done);
 barrier.track("startTool","user",command);
 fireEvent.keyDown(left.parentElement,{key:"Escape"});
 left.focus();
 const captured=!fireEvent.keyDown(left,{key:"x",isComposing:row.composing});
 right.focus();
 if(row.change==="move")right.parentElement.appendChild(left);
 if(row.change==="replace"){
  const replacement=left.parentElement.cloneNode(false);
  left.parentElement.parentElement.appendChild(replacement);
  replacement.appendChild(left);
 }
 if(row.change==="readonly")left.readOnly=true;
 if(row.change==="remove")left.remove();
 if(row.change==="disable")left.disabled=true;
 await act(async()=>{resolve({kind:"applied"});await command});
 await act(async()=>{await new Promise(done=>setTimeout(done,10))});
 if(captured!==row.held||left.value!==row.origin||right.value!==row.other)errors.push([row.change,captured,left.value,right.value]);
 view.unmount();
}
const test=fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/held-controls.test.tsx","utf8");
const source=test.slice(test.indexOf('  it("keeps every'),test.indexOf('  it("keeps holding'));
const deferred=()=>{let resolve;const promise=new Promise(done=>resolve=done);return {promise,resolve}};
let verify;
const it=(_,run)=>verify=run();
const expect=got=>({toBe:expected=>assert.equal(got,expected)});
const execute=ts.transpileModule(source,{fileName:"test.tsx",compilerOptions:{target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX,module:ts.ModuleKind.CommonJS}}).outputText;
const ports={exports:{},...React,...held,...order,expect,it,deferred,render,act,require};
Function(...Object.keys(ports),execute)(...Object.values(ports));
await verify;
console.log("Late search typing passed");
assert.deepEqual(errors,[]);
console.log("Held delivery passed",cases.length);
}
