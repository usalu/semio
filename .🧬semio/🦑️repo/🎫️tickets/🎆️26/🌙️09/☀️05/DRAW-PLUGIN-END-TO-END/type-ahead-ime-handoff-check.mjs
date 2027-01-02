
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { JSDOM } from "jsdom";
import { transform } from "esbuild";

const host = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost";
const ui = "🧰️framework/🔨️modules/🖱️ui";
const fixture = JSON.parse(await readFile(resolve(host,"🧪️tests/🧫️fixtures/📝️text/ime-handoff.json"),"utf8"));
const corpus = JSON.parse(await readFile(resolve(ui,"🎬️scene/🔤️text-overlay/🧪️tests/🧫️fixtures/🔣️.json"),"utf8"));
const dom = new JSDOM("<!doctype html><body></body>", { pretendToBeVisual:true });
const win = dom.window;
for (const name of ["window","document","navigator","Node","HTMLElement","HTMLCanvasElement","HTMLTextAreaElement","Event","InputEvent","MouseEvent","CompositionEvent"]) {
  const value = name === "window" ? win : win[name];
  Object.defineProperty(globalThis, name, {value, configurable:true, writable:true});
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const React = await import("react");
const jsx = await import("react/jsx-runtime");
const {createRoot} = await import("react-dom/client");
const {act, createElement: element, Fragment, forwardRef, useRef} = React;
const overlay = await import(resolve(ui,"🎬️scene/🔤️text-overlay/🟦️.ts"));
const lanes = await import(resolve(ui,"🎬️scene/🛤️lanes/🧩️records/🟦️.ts"));
const Row = forwardRef(({ orientation, wrap, framed, ...props }, ref) => element("div", {...props, ref}));
const modules = {
  "react/jsx-runtime": jsx,
  "@semio-tech/ui-react": {SharedBorderRow:Row, SharedBorderRowCell:Row},
  "@semio-tech/framework": {...overlay, canvas2dLayerRecords:lanes.canvas2dLayerRecords},
  "../../⚛️react-port/🟦️.ts": React,
  "../../⏯️tool-run-trace/🟦️.tsx": {usePrefersReducedMotion:() => true},
  "../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts": {writeSystemClipboardText:() => assert.fail("unexpected clipboard call")},
  "../../⌨️editor-input/🟦️.ts": {isEditorControlTarget:() => false},
  "../🧾️meta/🟦️.ts": {canvasMetaValueV1:(json,key) => lanes.canvas2dLayerRecords(json ?? "[]").find(row => row?.role === "meta" && row[key] !== undefined)?.[key]},
  "../📷️camera-math/🟦️.ts": {screenToWorldLogical:() => assert.fail("unexpected position lookup")},
  "../🧭️navigation/🟦️.ts": {canvasSpaceHeldV1:() => false},
  "./🧫️keys/🟦️.ts": {typedForTextV1:() => false},
};
async function actual(modulePath) {
  const path = resolve(host,modulePath);
  if (process.argv.includes("--real-imports")) return import(path);
  let source;
  if (process.argv.includes("--baseline")) {
    const run = Bun.spawn(["repo","tools","exec","--light","git","--","show","HEAD:"+host+"/"+modulePath],{stdout:"pipe"});
    const output = await new Response(run.stdout).text();
    assert.equal(await run.exited,0);
    source = output.replace(/^Run [^\n]*\n/,"").replace(/\nRun [^\n]*ended with exit code[^\n]*\n?$/,"");
  } else source = await readFile(path,"utf8");
  const {code} = await transform(source,{loader:"tsx",format:"cjs",jsx:"automatic"});
  const module = {exports:{}};
  const require = (name) => {
    assert(Object.hasOwn(modules,name),"Unexpected import: "+name);
    return modules[name];
  };
  new Function("require","module","exports",code)(require,module,module.exports);
  return module.exports;
}
const {useCanvasTypeAheadV1} = await actual("🔤️type-ahead/🟦️.tsx");
const {Canvas2dTextOverlay,parseCanvas2dTextOverlay} = await actual("🔤️text-overlay/🟦️.tsx");
const labels = { name:"Draw", kept:"kept", tooLong:"refused", late:"late", retry:"retry",resume:"continue", copy:"copy", copied:"copied",copyFailed:"failed",discard:"discard" };
const camera = {current:{x:0,y:0,zoom:1}};
function Host({published, send}) {
  const surface = useRef(null);
  const ahead = useCanvasTypeAheadV1({surface,camera,ahead:{release:true,boxes:[]},editing:!!published,labels});
  const layersJson = JSON.stringify([{id:"meta:utility",role:"meta",textEdit:published}]);
  return element("div",{ref:surface,tabIndex:0},element("canvas",{onPointerUp:()=>ahead.physicalPress("release",0,0)}),ahead.element,
    element(Canvas2dTextOverlay,{published:parseCanvas2dTextOverlay(layersJson),camera:camera.current,viewportWidth:800,viewportHeight:600,surface,onDispatch:send,prepareTyped:ahead.prepare,takeTyped:ahead.take,deferTyped:ahead.defer,holdsUnsettledText:ahead.holdsUnsettledText}));
}
for (const row of fixture.cases) {
  const target = document.createElement("section");
  document.body.append(target);
  const root = createRoot(target), events = [];
  const render = (published) => root.render(element(Host,{published,send:(action,args)=>events.push([action,args])}));
  const dispatch = (node,event) => node.dispatchEvent(event);
  const input = (source, value, isComposing, inputType="insertText") => {
    source.value = value;
    dispatch(source,new win.InputEvent("input",{bubbles:true,data:value,isComposing,inputType}));
  };
  try {
    await act(() => render());
    const source=target.querySelector("[data-text-ahead]");
    await act(() => {
      dispatch(target.querySelector("canvas"),new win.MouseEvent("pointerup",{bubbles:true,button:0}));
      dispatch(source,new win.CompositionEvent("compositionstart",{bubbles:true}));
      input(source,row.interim,true,"insertCompositionText");
    });
    assert.equal(document.activeElement,source,row.name);
    await act(() => render({...corpus.overlay,live:row.live,...(row.limit===null?{}:{limit:row.limit})}));
    assert(document.activeElement===source,row.name+" moved focus on arrival");
    assert.equal(source.value,row.interim,row.name);
    assert.deepEqual(events,[],row.name);
    await act(() => {
      if (row.boundary === "continue") input(source,row.committed,false,"insertCompositionText");
      dispatch(source,new win.CompositionEvent("compositionend",{bubbles:true}));
    });
    assert.equal(document.activeElement,source,row.name+" moved focus at compositionend");
    assert.deepEqual(events,[],row.name);
    if (row.intermediate) {
      await act(() => input(source,row.intermediate,false,"insertCompositionText"));
      assert.equal(document.activeElement,source,row.name+" moved focus on interim input");
      assert.deepEqual(events,[],row.name);
    }
    if (row.boundary==="continue") {
      const button=[...target.querySelectorAll("button")].find(button=>button.textContent===labels.resume);
      assert(button,row.name);
      await act(() => dispatch(button,new win.MouseEvent("click",{bubbles:true})));
    } else {
      if (row.boundary==="withdrawn") await act(() => render());
      if (row.boundary==="replacement") await act(() => render({...corpus.overlay,id:"replacement"}));
      await act(() => input(source,row.committed,false,"insertFromComposition"));
    }
    const written=events.filter(([action])=>action===corpus.overlay.actions.input);
    if (row.boundary === "withdrawn" || row.boundary === "replacement") {
      assert(!events.some(([action]) => action === corpus.overlay.actions.commit), row.name + " committed an editor that never received input");
    }
    if (row.expected === null) {
      assert.equal(source.value,row.committed,row.name+" lost source text");
      if (row.boundary==="refused") {
        assert.equal(written.length,1,row.name);
        assert.equal(written[0][1].refused,true,row.name);
        assert.equal(written[0][1].value,corpus.overlay.value,row.name);
        assert.equal(target.querySelector("[data-text-ahead-frame]").style.visibility,"visible",row.name);
      } else assert.deepEqual(written,[],row.name);
    } else {
      const editor=target.querySelector("[data-canvas-text-overlay]");
      assert.equal(document.activeElement,editor,row.name+" focus after transfer");
      assert.equal(editor.value,row.expected,row.name);
      assert.equal(source.value,"",row.name);
      assert.equal(written.length,1,row.name);
      assert.equal(written[0][1].value,row.expected,row.name);
      if (row.live) assert.deepEqual(written[0][1].selection,[row.expected.length,row.expected.length],row.name);
    }
    console.log("passed: "+row.name);
  } finally {
    await act(() => root.unmount());
    target.remove();
  }
}
win.close();
