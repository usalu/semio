import { test, expect, mock } from "bun:test";
import { inspectPickedFilePreviewV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts";
test("bounded preview and cancellation", async () => {
 const c = new AbortController(); let requested = -1;
 const file = { slice: (_start: number, end: number) => { requested = end; return new Blob(["hello"]); } };
 const rows = await inspectPickedFilePreviewV1(file, { headBytes: 999999, inspect: bytes => [{ id: "size", label: { en: "Size" }, value: String(bytes.length) }] }, c.signal);
 expect(requested).toBe(65536); expect(rows?.[0]?.value).toBe("5");
 c.abort(); await expect(inspectPickedFilePreviewV1(file, { headBytes: 4, inspect: () => [] }, c.signal)).rejects.toBeDefined();
});

const React = await import("react");
mock.module("@semio-tech/ui-react", () => ({ SharedBorderRow: () => null, UIDialog: (props: { notice?: React.ReactNode }) => React.createElement("div", null, props.notice) }));
const { OpenWithPromptHostV1, OpenWithPrompt } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧭️open-with/🟦️.tsx");
test("superseding and choosing suppress late previews", async () => {
 const host = new OpenWithPromptHostV1(), signal = new AbortController().signal; let release!: (value: ArrayBuffer) => void; let inspected = 0;
 const file = { slice: () => ({ arrayBuffer: () => new Promise<ArrayBuffer>(resolve => { release = resolve; }) }) as Blob };
 const provider = { headBytes: 4, inspect: () => { inspected++; return []; } };
 const first = host.request({ name: "a", options: [], signal, preview: { file, provider } });
 expect(host.snapshot()?.preview?.kind).toBe("pending");
 await new Promise(resolve => setTimeout(resolve, 5));
 const second = host.request({ name: "b", options: [], signal }); expect(await first).toBeNull();
 release(new ArrayBuffer(4)); await Promise.resolve(); await Promise.resolve(); expect(inspected).toBe(0);
 host.choose(host.snapshot()!.id, ""); expect(await second).toBe(""); expect(host.snapshot()).toBeNull();
});

test("preview success, failure and cancellation do not affect decisions", async () => {
 const host = new OpenWithPromptHostV1(), c = new AbortController();
 const provider = { headBytes: 2, inspect: (bytes: Uint8Array) => [{ id: "head", label: { en: "Head", de: "Kopf" }, value: new TextDecoder().decode(bytes) }] };
 const picked = host.request({ name: "x", options: [], signal: c.signal, preview: { file: new Blob(["hello"]), provider } });
 for (let n = 0; n < 20 && host.snapshot()?.preview?.kind === "pending"; n++) await new Promise(resolve => setTimeout(resolve, 0));
 expect(host.snapshot()?.preview).toEqual({ kind: "ready", rows: [{ id: "head", label: { en: "Head", de: "Kopf" }, value: "he" }] });
 host.choose(host.snapshot()!.id, ""); expect(await picked).toBe("");
 const failing = host.request({ name: "bad", options: [], signal: c.signal, preview: { file: new Blob(), provider: { headBytes: 1, inspect: () => { throw Error("bad"); } } } });
 for (let n = 0; n < 20 && host.snapshot()?.preview?.kind === "pending"; n++) await new Promise(resolve => setTimeout(resolve, 0));
 expect(host.snapshot()?.preview?.kind).toBe("unavailable"); host.cancel(host.snapshot()!.id); expect(await failing).toBeNull();
});

test("preview states satisfy the language-neutral schema with independent validator", async () => {
 const { default: Ajv2020 } = await import("ajv/dist/2020.js");
 const schema = await Bun.file(new URL("./picked-preview.schema.json", import.meta.url)).json();
 const validate = new Ajv2020().compile(schema);
 expect(validate({ kind: "pending" })).toBe(true);
 expect(validate({ kind: "unavailable" })).toBe(true);
 expect(validate({ kind: "ready", rows: [{ id: "header", label: { en: "Header", de: "Kopf" }, value: "IFC4" }] })).toBe(true);
 expect(validate({ kind: "ready", rows: [{ id: "", label: {}, value: 1 }] })).toBe(false);
});

test("retained sniff avoids normal read, expands incomplete head once, and honors cancellation", async () => {
 let reads = 0, inspections = 0; const encoder = new TextEncoder();
 const file = { slice: (_start: number, end: number) => { reads++; return new Blob(["complete header".slice(0, end)]); } };
 const provider = { headBytes: 65536, inspect: (head: Uint8Array) => { inspections++; return new TextDecoder().decode(head).includes("header") ? [{ id: "h", label: { en: "Header" }, value: "ok" }] : null; } };
 const signal = new AbortController().signal;
 expect((await inspectPickedFilePreviewV1(file, provider, signal, { bytes: encoder.encode("complete header"), totalBytes: 100 }))?.[0]?.value).toBe("ok");
 expect(reads).toBe(0); expect(inspections).toBe(1);
 inspections = 0; expect((await inspectPickedFilePreviewV1(file, provider, signal, { bytes: encoder.encode("complete"), totalBytes: 100 }))?.[0]?.value).toBe("ok");
 expect(reads).toBe(1); expect(inspections).toBe(2);
 inspections = 0; reads = 0; expect(await inspectPickedFilePreviewV1(file, provider, signal, { bytes: encoder.encode("complete"), totalBytes: 8 })).toBeNull();
 expect(reads).toBe(0); expect(inspections).toBe(1);
 const aborted = new AbortController(); aborted.abort(); await expect(inspectPickedFilePreviewV1(file, provider, aborted.signal, { bytes: encoder.encode("complete header"), totalBytes: 100 })).rejects.toBeDefined();
});

test("preview landmark takes keyboard focus", async () => {
 const { JSDOM } = await import("jsdom");
 const dom = new JSDOM("<!doctype html><html><body><div id=app></div></body></html>");
 const oldWindow = globalThis.window, oldDocument = globalThis.document;
 Object.assign(globalThis, { window: dom.window, document: dom.window.document, IS_REACT_ACT_ENVIRONMENT: true });
 const { createRoot } = await import("react-dom/client");
 const root = createRoot(dom.window.document.getElementById("app")!);
 const host = new OpenWithPromptHostV1(), controller = new AbortController();
 try {
  await React.act(async () => { host.request({ name: "x", options: [], signal: controller.signal, preview: { file: new Blob(["x"]), provider: { headBytes: 1, inspect: () => [] } } }); root.render(React.createElement(OpenWithPrompt, { host, locale: "en" })); });
  const region = dom.window.document.querySelector("section[aria-label=\"File preview\"]") as HTMLElement;
  expect(region.tabIndex).toBe(0); region.focus(); expect(dom.window.document.activeElement).toBe(region);
  expect(region.className).toContain("focus-visible:outline");
 } finally { await React.act(async () => { root.unmount(); host.dispose(); }); Object.assign(globalThis, { window: oldWindow, document: oldDocument }); dom.window.close(); }
});
