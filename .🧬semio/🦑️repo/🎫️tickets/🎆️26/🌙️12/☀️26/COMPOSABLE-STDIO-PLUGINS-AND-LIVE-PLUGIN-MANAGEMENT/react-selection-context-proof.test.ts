import { afterEach, describe, expect, it, mock } from "bun:test";
import { JSDOM } from "jsdom";

const dom = new JSDOM("<!doctype html><html><body></body></html>", { url: "http://localhost", pretendToBeVisual: true });
Object.assign(globalThis, { window: dom.window, document: dom.window.document, navigator: dom.window.navigator, Event: dom.window.Event, IS_REACT_ACT_ENVIRONMENT: true });
for (const name of Object.getOwnPropertyNames(dom.window)) {
  if (!(name in globalThis)) Object.defineProperty(globalThis, name, Object.getOwnPropertyDescriptor(dom.window, name)!);
}
mock.module("vitest", () => ({ expect, it }));
const root = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/", import.meta.url);
const interpreter = new URL("🗣️Interpreter/", root);
const { registerTests1 } = await import(new URL("🧪️tests/📊️table-picks/🟦️.tsx", interpreter).href);
const { UiDocumentStore } = await import(new URL("📃️UiDocumentStore/🟦️.tsx", root).href);
const { UiNodeView } = await import(new URL("🧱️node-tree/🟦️.tsx", interpreter).href);
const { tableWindowStepCellV1, tablePickRectangleV1 } = await import(new URL("📊️table-window/🟦️.ts", interpreter).href);
await import(new URL("🗺️element-host-registry/interaction-selection.test.ts", interpreter).href);
await registerTests1({ afterEach, describe, expect, it } as never, { UiDocumentStore, UiNodeView, tableWindowStepCellV1, tablePickRectangleV1 }, { url: new URL("🟦️.tsx", interpreter).href });
