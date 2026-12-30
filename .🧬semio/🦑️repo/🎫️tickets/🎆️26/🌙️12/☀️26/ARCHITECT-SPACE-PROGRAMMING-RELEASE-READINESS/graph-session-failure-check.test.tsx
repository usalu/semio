import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {JSDOM} from "jsdom";
import {act,createElement,Fragment,useEffect} from "react";
import {createRoot} from "react-dom/client";
import {renderToStaticMarkup} from "react-dom/server";
import {createGraphSession,registerWasmBindingsV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🪪️WasmSessionLoader/🟦️.tsx";
import {GraphAccessibleOutline} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/♿️outline/🟦️.tsx";
import {useGraphSessionLoadV1,GraphSessionFailureNoticeV1,GraphSessionPendingNoticeV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧭️wasm-graph-surface/⚠️session-load/🟦️.tsx";
import {useWindowInstanceIdState} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧭️wasm-graph-surface/🔶️window-instance-id/🟦️.tsx";
const cases=JSON.parse(readFileSync(new URL("./graph-session-failure-cases.json",import.meta.url),"utf8"));
const methodSpec=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📋️runtime/🔣️.json","utf8"));
const outline=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/♿️outline/🧫️fixtures/🔣️.json","utf8"));
const labels={nodes:"Nodes",wires:"Connections",problems:"Problems",input:"input",output:"output",open:"open",value:"value",result:"result",items:"items",more:"more",previous:"Previous",next:"Next",of:"of",all:"All",kinds:{node:"node"},states:{ok:"ready",queued:"waiting",computing:"computing",error:"error",blocked:"blocked",skipped:"skipped",disabled:"disabled"}};
type GraphScenario = () => { free(): void; syncFromScenePack(): void };
let graphScenario: GraphScenario;
class TestGraphSession {
  readonly scenario = graphScenario();
  free() { this.scenario.free(); }
  viewport() { return {x:0,y:0,zoom:1}; }
  syncFromScenePack() { this.scenario.syncFromScenePack(); }
}
for (const method of methodSpec.methods) if (!(method in TestGraphSession.prototype)) Object.defineProperty(TestGraphSession.prototype,method,{value:()=>undefined});
function surface(language:string,load:typeof createGraphSession,onFocus=(id:string)=>{}){return function Surface(){const state=useGraphSessionLoadV1(load);return createElement(Fragment,null,createElement(GraphAccessibleOutline,{scene:outline.scene,labels,onFocusNode:onFocus} as any),state.failed?createElement(GraphSessionFailureNoticeV1,{language,onRetry:state.retry}):state.pending?createElement(GraphSessionPendingNoticeV1,{language}):null,createElement("span",{"data-session":state.session?"ready":"none"}));};}
test("real async graph factory rejects visibly, retries, and releases its session",async()=>{
 const dom=new JSDOM("<div id=app></div>",{url:"https://example.test/"}),w=dom.window;const old={window:globalThis.window,document:globalThis.document,Element:globalThis.Element,HTMLElement:globalThis.HTMLElement,location:globalThis.location,IS_REACT_ACT_ENVIRONMENT:(globalThis as any).IS_REACT_ACT_ENVIRONMENT};Object.assign(globalThis,{window:w,document:w.document,Element:w.Element,HTMLElement:w.HTMLElement,location:w.location,IS_REACT_ACT_ENVIRONMENT:true});
 let attempts=0,freed=0;graphScenario=()=>({free:()=>{freed++;},syncFromScenePack:()=>{}});const unused=async()=>{throw Error("unused")};const retire=registerWasmBindingsV1({surface:unused,flow:unused,editor:unused,nodeGraph:async()=>{if(++attempts===1)throw Error("controlled graph load failure");return {default:async()=>{},GraphSession:TestGraphSession};}} as any);
 const root=createRoot(w.document.getElementById("app")!);const db=new Database(":memory:");try {
  const row=cases.locales[1];const focused:string[]=[];const Component=surface(row.locale,createGraphSession,id=>focused.push(id));await act(async()=>{root.render(createElement(Component));await new Promise(r=>setTimeout(r,0));});
  const outlineButton=w.document.querySelector<HTMLButtonElement>('[data-graph-outline-node="n"] > button')!;expect(outlineButton).toBeTruthy();await act(async()=>outlineButton.click());expect(focused).toEqual(["n"]);expect(w.document.querySelector('[role="alert"]')?.textContent).toContain(row.message);expect(w.document.querySelector('canvas[data-graph-presentation="presented"]')).toBeNull();
  const button=[...w.document.querySelectorAll("button")].find(b=>b.textContent===row.retry)!;expect(button).toBeDefined();const oracle=db.query("SELECT ? AS message, ? AS retry").get(row.message,row.retry) as any;expect(oracle).toEqual({message:row.message,retry:row.retry});
  await act(async()=>{button.click();await new Promise(r=>setTimeout(r,0));});expect(w.document.querySelector('[role="alert"]')).toBeNull();expect(w.document.querySelector('[data-session]')?.getAttribute("data-session")).toBe("ready");expect(attempts).toBe(2);
 }finally{await act(async()=>root.unmount());await Promise.resolve();retire();db.close();Object.assign(globalThis,old);w.close();}expect(freed).toBe(1);
});
test("late resolution after unmount is disposed without publication",async()=>{
 const dom=new JSDOM("<div id=app></div>"),w=dom.window;const old={window:globalThis.window,document:globalThis.document,Element:globalThis.Element,HTMLElement:globalThis.HTMLElement,IS_REACT_ACT_ENVIRONMENT:(globalThis as any).IS_REACT_ACT_ENVIRONMENT};Object.assign(globalThis,{window:w,document:w.document,Element:w.Element,HTMLElement:w.HTMLElement,IS_REACT_ACT_ENVIRONMENT:true});let resolve!:(x:any)=>void,freed=0;const load=()=>new Promise<any>(r=>resolve=r);const root=createRoot(w.document.getElementById("app")!);
 try{await act(async()=>root.render(createElement(surface("en",load))));await act(async()=>root.unmount());resolve({free:()=>freed++});await act(async()=>{await Promise.resolve();});expect(freed).toBe(1);expect(w.document.querySelector('[data-graph-presentation]')).toBeNull();}finally{Object.assign(globalThis,old);w.close();}
});

test("failure notice renders each authored locale",()=>{
 for(const row of cases.locales){const html=renderToStaticMarkup(createElement(GraphSessionFailureNoticeV1,{language:row.locale,onRetry:()=>{}}));const dom=new JSDOM(html);expect(dom.window.document.querySelector('[role="alert"]')?.textContent).toBe(row.message);expect(dom.window.document.querySelector("button")?.textContent).toBe(row.retry);dom.window.close();}
});
test("a superseded pending attempt retires only its own late session",async()=>{
 const dom=new JSDOM("<div id=app></div>"),w=dom.window;const old={window:globalThis.window,document:globalThis.document,Element:globalThis.Element,HTMLElement:globalThis.HTMLElement,IS_REACT_ACT_ENVIRONMENT:(globalThis as any).IS_REACT_ACT_ENVIRONMENT};Object.assign(globalThis,{window:w,document:w.document,Element:w.Element,HTMLElement:w.HTMLElement,IS_REACT_ACT_ENVIRONMENT:true});
 const resolves:((x:any)=>void)[]=[];const retired:string[]=[];const load=()=>new Promise<any>(r=>resolves.push(r));function View(){const state=useGraphSessionLoadV1(load);return createElement(Fragment,null,createElement("button",{onClick:state.retry},"retry"),createElement("span",{"data-ready":!!state.session}));}const root=createRoot(w.document.getElementById("app")!);
 try{await act(async()=>root.render(createElement(View)));await act(async()=>w.document.querySelector("button")!.click());expect(resolves).toHaveLength(2);await act(async()=>resolves[0]!({free:()=>retired.push("old")}));expect(retired).toEqual(["old"]);expect(w.document.querySelector("span")?.getAttribute("data-ready")).toBe("false");await act(async()=>resolves[1]!({free:()=>retired.push("new")}));expect(w.document.querySelector("span")?.getAttribute("data-ready")).toBe("true");await act(async()=>root.unmount());await Promise.resolve();expect(retired).toEqual(["old","new"]);}finally{Object.assign(globalThis,old);w.close();}
});

test("a refused scene preserves the outline and retries with the current scene", async () => {
  const dom = new JSDOM("<div id=app></div>", {url:"https://example.test/"});
  const w = dom.window;
  const old = {
    window:globalThis.window, document:globalThis.document, Element:globalThis.Element,
    HTMLElement:globalThis.HTMLElement, location:globalThis.location, getComputedStyle:globalThis.getComputedStyle,
    IS_REACT_ACT_ENVIRONMENT:(globalThis as any).IS_REACT_ACT_ENVIRONMENT,
  };
  Object.assign(globalThis, {
    window:w, document:w.document, Element:w.Element, HTMLElement:w.HTMLElement, location:w.location,
    getComputedStyle:w.getComputedStyle.bind(w), IS_REACT_ACT_ENVIRONMENT:true,
  });
  const row = cases.sceneUpdate;
  const db = new Database(":memory:");
  const retired:number[] = [];
  let sessionCount = 0, rejectScene = false;
  graphScenario = () => {
    const id = ++sessionCount;
    return {
      free: () => { retired.push(id); },
      syncFromScenePack: () => { if (id === 1 && rejectScene) throw Error("controlled graph scene refusal"); },
    };
  };
  const unused = async () => { throw Error("unused"); };
  const dispose = registerWasmBindingsV1({surface:unused,flow:unused,editor:unused,nodeGraph:async()=>({default:async()=>{},GraphSession:TestGraphSession})} as any);
  const original = {...outline.scene, nodes:outline.scene.nodes.slice(0,row.initialNodes)};
  const edited = {...original, nodes:[...original.nodes,{...original.nodes[0],id:"new-space",label:"New space"}]};
  const noop = () => {};
  function Surface({scene}:{scene:typeof original}) {
    const state = useWindowInstanceIdState({scene,onAction:noop,controllerId:"architect",surfaceId:"graph"});
    useEffect(() => {
      if (!state.graphLoadFailed) state.onSessionReady(state.sessionFactory());
    }, [state.graphLoadFailed,state.onSessionReady,state.sessionFactory]);
    return createElement(Fragment,null,
      createElement(GraphAccessibleOutline,{scene,labels,onFocusNode:noop} as any),
      state.graphLoadFailed ? createElement(GraphSessionFailureNoticeV1,{language:"en",onRetry:state.retryGraphLoad}) : null,
    );
  }
  const root = createRoot(w.document.getElementById("app")!);
  try {
    await act(async () => root.render(createElement(Surface,{scene:original})));
    expect(sessionCount).toBe(1);
    rejectScene = true;
    await act(async () => root.render(createElement(Surface,{scene:edited})));
    const expected = db.query("SELECT COUNT(*) AS nodes FROM json_each(?)").get(JSON.stringify(edited.nodes)) as {nodes:number};
    expect(expected.nodes).toBe(row.editedNodes);
    expect(w.document.querySelectorAll("[data-graph-outline-node]")).toHaveLength(expected.nodes);
    expect(w.document.querySelector('[role="alert"]')?.textContent).toBe(cases.locales[0].message);
    const retry = [...w.document.querySelectorAll("button")].find(button => button.textContent === cases.locales[0].retry)!;
    expect(retry).toBeDefined();
    expect(retired).toEqual(row.retiredBeforeRetry);
    await act(async () => retry.click());
    expect(w.document.querySelector('[role="alert"]')).toBeNull();
    expect(sessionCount).toBe(row.sessions);
    expect(retired).toEqual(row.retiredBeforeRetry);
    expect(w.document.querySelector('[data-graph-outline-node="new-space"]')).toBeTruthy();
  } finally {
    await act(async () => root.unmount());
    dispose();
    db.close();
    Object.assign(globalThis,old);
    w.close();
  }
  expect(retired).toEqual([1,2]);
});

test("pending graph notice clears when the actual load becomes ready or fails",async()=>{
 for(const row of cases.locales)for(const outcome of ["ready","failure"]){
  const dom=new JSDOM("<div id=app></div>"),w=dom.window;const old={window:globalThis.window,document:globalThis.document,Element:globalThis.Element,HTMLElement:globalThis.HTMLElement,IS_REACT_ACT_ENVIRONMENT:(globalThis as any).IS_REACT_ACT_ENVIRONMENT};Object.assign(globalThis,{window:w,document:w.document,Element:w.Element,HTMLElement:w.HTMLElement,IS_REACT_ACT_ENVIRONMENT:true});
  let accept!:(value:any)=>void,reject!:(error:Error)=>void;const load=()=>new Promise<any>((yes,no)=>{accept=yes;reject=no});const root=createRoot(w.document.getElementById("app")!);const db=new Database(":memory:");
  try{
   await act(async()=>root.render(createElement(surface(row.locale,load))));
   const oracle=db.query("select ? as pending").get(row.pending) as {pending:string};expect(w.document.querySelector('[data-graph-load-status][role="status"]')?.textContent).toBe(oracle.pending);expect(w.document.querySelector('[data-graph-outline-node="n"]')).toBeTruthy();
   await act(async()=>{if(outcome==="ready")accept({free:()=>{}});else reject(Error("controlled failure"));await Promise.resolve()});
   expect(w.document.querySelector('[data-graph-load-status][role="status"]')).toBeNull();
   if(outcome==="ready")expect(w.document.querySelector('[data-session]')?.getAttribute("data-session")).toBe("ready");else expect(w.document.querySelector('[role="alert"]')?.textContent).toContain(row.message);
  }finally{await act(async()=>root.unmount());db.close();Object.assign(globalThis,old);w.close()}
 }
});

test("pending notice exposes both languages without assuming an unsupported locale",()=>{
 const db=new Database(":memory:");try{const expected=db.query("select ? || ' | ' || ? as text").get(cases.locales[0].pending,cases.locales[1].pending) as {text:string};expect(expected.text).toBe(cases.unknownPending.message);const html=renderToStaticMarkup(createElement(GraphSessionPendingNoticeV1,{language:cases.unknownPending.locale}));const dom=new JSDOM(html);expect(dom.window.document.querySelector('[data-graph-load-status][role="status"]')?.textContent).toBe(expected.text);dom.window.close()}finally{db.close()}
});
