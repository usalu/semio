const setup=require("fs").readFileSync(require("path").join(__dirname,"form-ownership.cjs"),"utf8").split("load(file);")[0];
Function("require",setup+String.raw`
const [stage,picks,fixturePath]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🗂️picks/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🧪️tests/controls.json"].map(p=>path.resolve(p));
ports["react/jsx-runtime"]=require("react/jsx-runtime");
ports[path.resolve(path.dirname(stage),"../../🏷️labels/🟦️.tsx")]={shellLabel:k=>k};
const source=fs.readFileSync(stage,"utf8");
const {ArgumentOptionsContext}=load(picks);
globalThis.HTMLInputElement=window.HTMLInputElement;const controls={};
const js=ts.transpileModule(source+";export {useArgumentOptions};",{fileName:stage,compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS,jsx:ts.JsxEmit.ReactJSX}}).outputText;
Function("require","exports",js)(key=>load(key.startsWith(".")?path.resolve(path.dirname(stage),key):key),controls);
const {renderHook,act}=ports["@testing-library/react"],{kinds,first,second,enter}=load(fixturePath).default;
(async()=>{
 let options=async()=>first;
 const calls=[];
 const h=renderHook(k=>controls.useArgumentOptions(k),{initialProps:kinds[0],wrapper:({children})=>ports.react.createElement(ArgumentOptionsContext.Provider,{value:{options}},children)});
 await act(async()=>{});
 assert.deepEqual(h.result.current.rows,first);
 options=(asked,signal)=>new Promise(resolve=>calls.push({asked,signal,resolve}));
 h.rerender(kinds[0]);
 assert.equal(h.result.current.rows,undefined);
 await act(async()=>{});
 assert.deepEqual(calls[0].asked,kinds[0]);
 h.rerender(kinds[1]);
 await act(async()=>{});
 assert.equal(calls[0].signal.aborted,true);
 await act(async()=>calls[1].resolve(second));
 await act(async()=>calls[0].resolve(first));
 assert.deepEqual(h.result.current.rows,second);
 h.rerender([...kinds[1]]);
 assert.equal(calls.length,2);
 h.unmount();
 assert.equal(calls[1].signal.aborted,true);
 console.log("Passed source, kind, cancellation and late option replies");
 for(const [type,props,expected] of enter){
 const target=document.createElement("input");target.type=type;
 if(props.invalid)target.setAttribute("aria-invalid","true");
 assert.equal(controls.stagedSubmitKeyV1({key:"Enter",...props,target,nativeEvent:{isComposing:props.composing}}),expected,type);
 }
 console.log("Passed",enter.length,"submission scenarios");
})().catch(err=>{process.exitCode=1;console.log(err.message)});
`)(require);
