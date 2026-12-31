import { test, expect, mock } from "bun:test";
import { JSDOM } from "jsdom";
import * as React from "react";

const dom = new JSDOM("<!doctype html><html><body><div id=app></div></body></html>", { url: "https://example.test/" });
for (const name of ["window", "document", "navigator", "Node", "Element", "HTMLElement", "DocumentFragment", "MutationObserver", "Event", "KeyboardEvent", "MouseEvent", "getComputedStyle"]) Object.defineProperty(globalThis, name, { value: (dom.window as any)[name], configurable: true, writable: true });
(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
const { createRoot } = await import("react-dom/client");
const { UIDialog } = await import("../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📨️UIDialog/🟦️.tsx");
const { SharedBorderRow } = await import("../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx");
mock.module("@semio-tech/ui-react", () => ({ UIDialog, SharedBorderRow }));
const { OpenWithPrompt, OpenWithPromptHostV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧭️open-with/🟦️.tsx");

test("real dialog renders localized metadata and dismisses by Escape", async () => {
 const host = new OpenWithPromptHostV1(), controller = new AbortController();
 const root = createRoot(document.getElementById("app")!);
 let decision!: Promise<string | null>;
 try {
  await React.act(async () => {
   decision = host.request({ name: "model.ifc", signal: controller.signal, options: [{ id: "one", label: "One" }, { id: "two", label: "Two" }], preview: { file: new Blob(["hello"]), provider: { headBytes: 5, inspect: () => [{ id: "name", label: { en: "Name", de: "Dateiname" }, value: "A very long model name" }] } } });
   root.render(<OpenWithPrompt host={host} locale="de" />);
   await new Promise(resolve => setTimeout(resolve, 20));
  });
  const dialog = document.querySelector("[role=dialog]")!; expect(dialog).toBeTruthy();
  const region = dialog.querySelector("section[aria-label=Dateivorschau]") as HTMLElement; expect(region).toBeTruthy();
  expect(region.querySelector("dt")?.textContent).toBe("Dateiname"); expect(region.querySelector("dd")?.textContent).toBe("A very long model name");
  expect(region.querySelector("dl")?.style.display).toBe("grid"); expect((region.querySelector("dd") as HTMLElement).style.overflowWrap).toBe("anywhere");
  const radios = dialog.querySelectorAll<HTMLInputElement>("input[type=radio]"); expect(radios.length).toBe(2); expect(radios[0].checked).toBe(true);
  await React.act(async () => { radios[1].click(); }); expect(radios[1].checked).toBe(true);
  region.focus(); expect(document.activeElement).toBe(region);
  await React.act(async () => { region.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })); });
  expect(await decision).toBeNull(); expect(host.snapshot()).toBeNull();
 } finally { controller.abort(); await React.act(async () => { root.unmount(); host.dispose(); }); }
});

test("real dialog Enter accepts selected editor and abort suppresses pending metadata", async () => {
 const host = new OpenWithPromptHostV1(), controller = new AbortController();
 const root = createRoot(document.getElementById("app")!);
 let decision!: Promise<string | null>; let inspectCount = 0;
 try {
  await React.act(async () => { decision = host.request({ name: "open.ifc", signal: controller.signal, options: [{ id: "one", label: "One" }, { id: "two", label: "Two" }], preview: { file: new Blob(["x"]), provider: { headBytes: 1, inspect: () => [{ id: "schema", label: { en: "Schema", de: "Schema" }, value: "IFC4" }] } } }); root.render(<OpenWithPrompt host={host} locale="en" />); await new Promise(resolve => setTimeout(resolve, 20)); });
  const region = document.querySelector("section[aria-label=\"File preview\"]") as HTMLElement; expect(region.querySelector("dt")?.textContent).toBe("Schema");
  const radio = document.querySelector<HTMLInputElement>("input[type=radio]")!; radio.focus(); expect(document.activeElement).toBe(radio);
  await React.act(async () => { radio.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })); });
  expect(await decision).toBe("one"); expect(document.querySelector("[role=dialog]")).toBeNull();
  const c2 = new AbortController(); let pending!: Promise<string | null>;
  await React.act(async () => { pending = host.request({ name: "late.ifc", signal: c2.signal, options: [], preview: { file: new Blob(["x"]), provider: { headBytes: 1, inspect: () => { inspectCount++; return []; } } } }); expect(host.snapshot()?.preview?.kind).toBe("pending"); c2.abort(); await new Promise(resolve => setTimeout(resolve, 20)); });
  expect(await pending).toBeNull(); expect(inspectCount).toBe(0); expect(document.querySelector("[role=dialog]")).toBeNull();
 } finally { controller.abort(); await React.act(async () => { root.unmount(); host.dispose(); }); }
});
