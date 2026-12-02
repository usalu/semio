import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { JSDOM } from "jsdom";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const interpreter = `${root}/🗣️Interpreter`;
const load = (name: string) => import(pathToFileURL(resolve(name)).href);
const dom = new JSDOM();
Object.assign(globalThis, { window: dom.window, document: dom.window.document, HTMLElement: dom.window.HTMLElement });
const { renderHook } = await import("@testing-library/react");
const { createElement } = await load(`${root}/⚛️react-port/🟦️.ts`);
const { GuestDocumentWindowContext } = await load(`${interpreter}/🧭️local-document-owner/🟦️.ts`);
const { TreeWindowContext } = await load(`${interpreter}/🪟️tree-windows/🟦️.ts`);
const { useSceneResourceTexts } = await load(`${interpreter}/🚚️surface-scene-lanes/⚛️receive/🟦️.ts`);
const { window, surface, bodyKey, ref, segments, firstPage } = await Bun.file(resolve(interpreter, "🧪️tests/🚚️surface-scene-lanes/🔣️resources.json")).json();
const [first, second] = segments.map(({ owner, digest, bytes }) => `framework.resource.v1.${owner}.${digest}.${bytes}`);
const record = { key: surface, children: [1] };
const carrier = (key: string, ...children: number[]) => ({ key, children, component: { type: "container" } });
const leaf = (value: string) => ({ key: "text", children: [], component: { type: "text", value } });
const firstText = firstPage.scalar.repeat(firstPage.repeat);
const nodes = new Map<number, ReturnType<typeof carrier> | ReturnType<typeof leaf>>([
  [1, carrier(bodyKey, 2, 3)],
  [2, carrier(`${first}.1`, 4)],
  [3, carrier(`${second}.1`)],
  [4, leaf(firstText)],
]);
const requests: Array<[string, number]> = [];
const store = { getState: () => ({ nodes }) };
const wrapper = ({ children }) => createElement(GuestDocumentWindowContext.Provider, { value: window },
  createElement(TreeWindowContext.Provider, { value: { setFormPage: (key, page) => requests.push([key, page]) } }, children));
const hook = renderHook(() => useSceneResourceTexts(record, store, [ref], [{ lane: ref.lane, bodyKey }]), { wrapper });
try {
  assert.deepEqual(requests, [[first, 2]]);
  nodes.set(1, carrier(bodyKey, 5));
  hook.rerender();
  assert.deepEqual(requests, [[first, 2]]);
  nodes.set(5, leaf(firstText + "ä🧱y"));
  hook.rerender();
  assert.deepEqual(requests, [[first, 2]]);
  nodes.set(5, leaf(firstText + "ä🧱x"));
  hook.rerender();
  assert.deepEqual(requests, [[first, 2], [first, 0]]);
  assert.equal(hook.result.current.progress, undefined);
  console.log("The live receiver kept a partial lane and retired its prior request when verified inline text arrived.");
} finally {
  hook.unmount();
  dom.window.close();
}
