import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { inputCommitReceiptMatchesPublicationV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
const require=createRequire(process.cwd()+"/package.json"), React=require("react"),{createRoot}=require("react-dom/client"),{JSDOM}=require("jsdom");
const dom=new JSDOM("<!doctype html>",{url:"http://localhost/"});
Object.assign(globalThis,{window:dom.window,document:dom.window.document,sessionStorage:dom.window.sessionStorage,IS_REACT_ACT_ENVIRONMENT:true});
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/";
let store=readFileSync(root+"💾️draft-checkpoint/🟦️.ts","utf8");
function change(from:string,to:string) { assert.equal(store.split(from).length,2,"checkpoint anchor drift"); store=store.replace(from,to); }
change("Readonly<{ base: string; draft: string }>","Readonly<{ base: string; draft: string; hold: boolean }>");
change('return checkpoint.draft === published ? "discard" :','return checkpoint.hold ? "conflict" : checkpoint.draft === published ? "discard" :');
change('typeof value.draft !== "string") return null;','typeof value.draft !== "string" || !("hold" in value) || typeof value.hold !== "boolean") return null;');
change('return { base: value.base, draft: value.draft };','return { base: value.base, draft: value.draft, hold: value.hold };');
change('if (readCheckpointV1(storage, key)?.draft === published) writeCheckpointV1(storage, key, null);','const saved = readCheckpointV1(storage,key); if (saved && !saved.hold && saved.draft === published) writeCheckpointV1(storage, key, null);');
store=store.replace(/\bexport /g,"");
const ccode=new Bun.Transpiler({loader:"ts"}).transformSync(store);
const cp=new Function(ccode+"\nreturn {checkpointOutcomeV1,discardPublishedCheckpointV1,readCheckpointV1,writeCheckpointV1};")();
const source=readFileSync(root+"✍️input-views/🟦️.tsx","utf8"), fixture=readFileSync(new URL("./draft-hook-order-regression.ts",import.meta.url),"utf8");
const begin=source.indexOf("type DraftPending ="),end=source.indexOf("function inputDraftScope(",begin),a=fixture.indexOf("let extracted ="),b=fixture.indexOf("\nconst receipt =",a);
assert.ok(begin>=0&&end>begin&&a>=0&&b>a);
const transform=new Bun.Transpiler({loader:"ts"}).transformSync(fixture.slice(a,b)+"\nreturn code;");
const code=new Function("source","begin","end","assert","Bun","process",transform)(source,begin,end,assert,Bun,{argv:["--candidate","--revisit"]});
const hook=new Function("useState","useRef","useEffect","browserDraftStorageV1","checkpointOutcomeV1","discardPublishedCheckpointV1","readCheckpointV1","writeCheckpointV1","inputCommitReceiptMatchesPublicationV1","INPUT_COMMIT_CAPACITY_V1",code+"\nreturn useCommitDraft;")(React.useState,React.useRef,React.useEffect,()=>sessionStorage,cp.checkpointOutcomeV1,cp.discardPublishedCheckpointV1,cp.readCheckpointV1,cp.writeCheckpointV1,inputCommitReceiptMatchesPublicationV1,64);
const receipt=(revision:string)=>({kind:"applied",inputSeq:1,commit:{revision,operation:"1"}});
async function run(strict:boolean,order:"publication-first"|"receipt-first",mode:"unqueued"|"queued"|"foreign"|"foreign-same"|"discard"|"reset"|"reload-pending"|"flush") {
  sessionStorage.clear();let owner={},published="A",revision="1",output:any,sends=0;const resolvers:((v:any)=>void)[]=[];
  const send=()=>{sends++;return new Promise(r=>resolvers.push(r));};
  const host=document.createElement("div");document.body.appendChild(host);let app=createRoot(host);
  function Probe(){output=hook(published,"scope","guard",revision,send,(x:string)=>x,owner,"key");return React.createElement("span",null,output[0]);}
  const render=async()=>React.act(async()=>app.render(strict?React.createElement(React.StrictMode,null,React.createElement(Probe)):React.createElement(Probe)));
  await render();await React.act(async()=>output[1]("B"));await React.act(async()=>output[2]("B"));await React.act(async()=>output[1]("A"));
  assert.deepEqual(cp.readCheckpointV1(sessionStorage,"key"),{base:"A",draft:"A",hold:true});
  if(mode==="queued"||mode==="flush")await React.act(async()=>output[2]("A"));
  if(mode==="reload-pending"){
    await React.act(async()=>app.unmount());owner={};app=createRoot(host);await render();
    assert.equal(output[0],"A");assert.equal(output[4],true);assert.equal(sends,1);
    await React.act(async()=>output[2]("A",true));assert.equal(sends,1);
    assert.deepEqual(cp.readCheckpointV1(sessionStorage,"key"),{base:"A",draft:"A",hold:true});
  }else if(mode==="discard"){
    await React.act(async()=>output[3]());assert.equal(cp.readCheckpointV1(sessionStorage,"key"),null);
    published="B";revision="2";await render();await React.act(async()=>resolvers[0](receipt("2")));
    assert.equal(output[0],"B");assert.equal(cp.readCheckpointV1(sessionStorage,"key"),null);
  }else{
    published=mode==="foreign"?"X":"B";revision=mode==="foreign"||mode==="foreign-same"?"3":"2";
    if(order==="publication-first"){await render();await React.act(async()=>resolvers[0](receipt("2")));}
    else{await React.act(async()=>resolvers[0](receipt("2")));await render();}
    assert.equal(output[0],"A");
    if(mode==="foreign"||mode==="foreign-same"){assert.equal(output[4],true);assert.deepEqual(cp.readCheckpointV1(sessionStorage,"key"),{base:"A",draft:"A",hold:true});}
    else if(mode==="reset"){await React.act(async()=>output[3]());assert.equal(output[0],"B");assert.equal(cp.readCheckpointV1(sessionStorage,"key"),null);}
    else if(mode==="flush"){
      assert.equal(sends,2);published="A";revision="3";await render();await React.act(async()=>resolvers[1](receipt("3")));
      assert.equal(output[0],"A");assert.equal(cp.readCheckpointV1(sessionStorage,"key"),null);
    }else{
      assert.deepEqual(cp.readCheckpointV1(sessionStorage,"key"),{base:"B",draft:"A",hold:mode==="queued"});
      await React.act(async()=>app.unmount());owner={};app=createRoot(host);const before=sends;await render();
      assert.equal(output[0],"A");assert.equal(output[4],mode==="queued");assert.equal(sends,before+Number(mode==="unqueued"));
    }
  }
  await React.act(async()=>app.unmount());host.remove();
}
for(const strict of [false,true])for(const order of ["publication-first","receipt-first"] as const)for(const mode of ["unqueued","queued","foreign","foreign-same","discard","reset","reload-pending","flush"] as const)await run(strict,order,mode);
dom.window.close();console.log("held revisit React/jsdom: 32 controls passed");
