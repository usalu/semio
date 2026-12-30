import { JSDOM } from "jsdom";
import assert from "node:assert/strict";
const dom = new JSDOM("<!doctype html><html><body></body></html>", { url: "http://localhost" });
const w = dom.window;
for (const key of ["window", "document", "navigator", "HTMLElement"]) Object.defineProperty(globalThis, key, { value: key === "window" ? w : (w as any)[key], configurable: true });
const React = await import("react");
const { render, cleanup, act } = await import("@testing-library/react/pure");
const base = process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
const owners = await import(base + "🗣️Interpreter/🧭️local-document-owner/🟦️.ts");
const images = await import(base + "🌐️World3dHost/🎨️mesh-render/🪟️scene-images/🟦️.ts");
const registry = new owners.LocalDocumentOwnerRegistryV1();
const owner = registry.acquire({pluginId:"p",appId:"a",sessionInstanceId:1,runtimeKey:"r",clientInstanceId:"c"});
const other = registry.acquire({pluginId:"p",appId:"a",sessionInstanceId:2,runtimeKey:"r2",clientInstanceId:"c2"});
function Publisher({ value }: { value: string }) {
  images.useWorldSceneImagePublication(React.useMemo(() => [{id:"image-0",image:{mime:"image/png",base64:value}}], [value]));
  return null;
}
function Viewer({ id }: { id: string }) {
  const src = images.useWorldSceneImageSource("image-0");
  return React.createElement("span", { "data-testid": id }, src);
}
function scope(ownerValue: typeof owner, windowId: string, ...children: React.ReactNode[]) {
  return React.createElement(owners.LocalDocumentOwnerContext.Provider,{value:ownerValue},
    React.createElement(owners.LocalDocumentWindowContext.Provider,{value:windowId},...children));
}
function app(show: boolean, conflicting: boolean) {
  return React.createElement(React.Fragment, null,
    scope(owner,"first",show ? React.createElement(Publisher,{value:"AQID",key:"p"}) : null,conflicting ? React.createElement(Publisher,{value:"BAUG",key:"q"}) : null,React.createElement(Viewer,{id:"first",key:"v"})),
    scope(owner,"second",React.createElement(Viewer,{id:"second"})),
    scope(other,"first",React.createElement(Viewer,{id:"other"})));
}
try {
  const view = render(app(true,false));
  assert.equal(view.getByTestId("first").textContent,"data:image/png;base64,AQID");
  assert.equal(view.getByTestId("second").textContent,"image-0");
  assert.equal(view.getByTestId("other").textContent,"image-0");
  view.rerender(app(true,true));
  assert.equal(view.getByTestId("first").textContent,"image-0");
  view.rerender(app(true,false));
  assert.equal(view.getByTestId("first").textContent,"data:image/png;base64,AQID");
  act(() => registry.retireAll());
  assert.equal(view.getByTestId("first").textContent,"image-0");
  console.log("scene image React lifecycle passed: document/window isolation, conflict, removal and retirement");
} finally { cleanup(); dom.window.close(); }
