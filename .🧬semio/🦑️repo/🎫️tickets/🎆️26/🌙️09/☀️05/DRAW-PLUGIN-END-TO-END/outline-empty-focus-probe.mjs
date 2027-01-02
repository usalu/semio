import { JSDOM } from "jsdom";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const dom=new JSDOM("<!doctype html><html><body><div id=root></div></body></html>",{url:"https://example.test/",pretendToBeVisual:true}),{window}=dom;
for(const name of ["window","document","Node","HTMLElement","Element","Event","KeyboardEvent","MouseEvent","MutationObserver","getComputedStyle"])globalThis[name]=name==="window"?window:name==="document"?window.document:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const React=await import("react"),{createRoot}=await import("react-dom/client"),{plugin}=await import("bun");
if (!process.argv.includes("--real-imports")) {
  const row = "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx";
  const { SharedBorderRow } = await import(pathToFileURL(resolve(row)).href);
  plugin({name:"outline-isolation",setup(build){build.module("@semio-tech/ui-react",()=>({exports:{SharedBorderRow,useTranslation:()=>({i18n:{language:"en"}}),windowChromeScrollClearanceVar:"--top"},loader:"object"}));build.module("@semio-tech/framework",()=>({exports:{canvas2dLayerRecords:JSON.parse},loader:"object"}));}});
}
const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🌳️outline/🟦️.tsx";
const {SelectionOutlineV1}=await import(pathToFileURL(resolve(file)).href);
const {readFileSync}=await import("node:fs");
const fixture = file.replace("/🌳️outline/🟦️.tsx", "/🧪️tests/🌳️outline/focus-retirement.json");
const cases = JSON.parse(readFileSync(fixture, "utf8"));
const base = { label: "Layers", hint: "", domainId: "layers", granularity: "layer", total: 2, offset: 0,
  before: null, after: null, summary: "1 selected", page: { domainId: "options", granularity: "option", keep: [], anchor: "a", step: 50 },
  rows: [{ id: "a", label: "A", selected: true }, { id: "b", label: "B", selected: false }] };
for (const { start, transition, focus, leaves } of cases) {
  const container = document.getElementById("root");
  const root = createRoot(container);
  const surface = document.createElement("button");
  const elsewhere = document.createElement("button");
  document.body.append(surface, elsewhere);
  let onLeaveCalls = 0;
  const view = outline => React.createElement(SelectionOutlineV1, { outline, onAction: () => {}, onLeave: () => {
    onLeaveCalls++;
    surface.focus();
  }});
  await React.act(async () => root.render(view(base)));
  const listbox = container.querySelector('[role="listbox"]');
  const button = container.querySelector("button");
  const starts = { listbox, button, elsewhere };
  await React.act(async () => starts[start].focus());
  if (document.activeElement !== starts[start]) throw new Error("Cannot establish starting focus");
  if (transition === "unmount") await React.act(async () => root.unmount());
  else {
    const next = transition === "updated" ? { ...base, summary: "Changed" }
      : transition === "empty" ? { ...base, total: 0, rows: [] } : null;
    await React.act(async () => root.render(view(next)));
  }
  const targets = { surface, elsewhere, body: document.body, listbox, button };
  const actual = Object.keys(targets).find(key => targets[key] === document.activeElement);
  console.log(JSON.stringify({ start, transition, actual, focus, onLeaveCalls, leaves }));
  if (actual !== focus || onLeaveCalls !== leaves) process.exitCode = 1;
  if (transition !== "unmount") await React.act(async () => root.unmount());
  surface.remove();
  elsewhere.remove();
}
dom.window.close();
