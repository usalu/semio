import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { JSDOM } from "jsdom";
import { jsdomAssets } from "./ifc-jsdom-assets.ts";
const assets = await jsdomAssets();
const dom = new JSDOM(assets.html, { url: "http://localhost/", pretendToBeVisual: true });
const win = dom.window;
for (const key of ["window", "document", "navigator", "HTMLElement", "HTMLInputElement", "HTMLSelectElement", "HTMLCanvasElement", "Event", "CustomEvent", "Option", "localStorage"]) Object.defineProperty(globalThis, key, { configurable: true, value: (win as any)[key] ?? (key === "window" ? win : undefined) });
Object.assign(globalThis, { devicePixelRatio: 1, requestAnimationFrame: () => 1, cancelAnimationFrame: () => {} });
const oldWorker = globalThis.Worker;
const requests: { worker: StubWorker; data: any }[] = [];
class StubWorker {
  onmessage: any = null; onerror: any = null; onmessageerror: any = null;
  postMessage(data: any) { requests.push({ worker: this, data }); }
  terminate() {}
}
Object.defineProperty(globalThis, "Worker", { configurable: true, value: StubWorker });
const abort = new AbortController(), timer = setTimeout(() => abort.abort("watchdog"), 5000);
const get = <T extends HTMLElement>(id: string) => { const el = win.document.getElementById(id); if (!el) throw Error(id); return el as T; };
const wait = async (f: () => boolean) => { while (!f()) { if (abort.signal.aborted) throw Error(`timeout requests=${requests.map(r => r.data.kind).join(",")} status=${get("status").textContent} disabled=${get<HTMLInputElement>("file").disabled}`); await new Promise(r => setTimeout(r, 10)); } };
let streams = 0;
try {
  const entry = await import(assets.entry), language = get<HTMLSelectElement>("language");
  language.value = "en"; language.dispatchEvent(new win.Event("change", { bubbles: true })); entry.activateIfcEditor();
  const input = get<HTMLInputElement>("file");
  const early = new File(["ISO-10303-21;HEADER;FILE_SCHEMA((\u0027IFC4\u0027));ENDSEC;DATA;/*", "x".repeat(300000), Uint8Array.of(0xc3, 0x28), "*/ENDSEC;END-ISO-10303-21;"], "late-invalid.ifc");
  const stream = early.stream.bind(early); Object.defineProperty(early, "stream", { value: () => { streams++; return stream(); } });
  Object.defineProperty(input, "files", { configurable: true, value: [early] }); input.dispatchEvent(new win.Event("change", { bubbles: true }));
  await wait(() => requests.length === 1); assert.equal(requests[0]!.data.kind, "detect");
  requests[0]!.worker.onmessage({ data: { kind: "detected", edition: "IFC4" } });
  await wait(() => requests.length === 2); assert.equal(requests[1]!.data.kind, "open"); assert.equal(requests[1]!.data.source, early); assert.equal(streams, 0);
  requests[1]!.worker.onmessage({ data: { kind: "error", encoding: true, message: "late invalid UTF-8" } });
  await wait(() => get("status").textContent?.includes("invalid UTF-8") === true); await wait(() => !input.disabled);
  const proto = resolve(process.env.IFC_EDITION_SOURCE_WORKER!);
  const text = await readFile(resolve(proto, "../📚️examples/🎬️demo/🏗️.ifc"), "utf8");
  const later = new File([text], "demo.ifc"); let laterStreams = 0; const laterStream = later.stream.bind(later);
  Object.defineProperty(later, "stream", { value: () => { laterStreams++; return laterStream(); } });
  Object.defineProperty(input, "files", { configurable: true, value: [later] }); input.dispatchEvent(new win.Event("change", { bubbles: true }));
  await wait(() => requests.length === 3); requests[2]!.worker.onmessage({ data: { kind: "detected", edition: "IFC4X3_ADD2" } });
  await wait(() => !get<HTMLButtonElement>("export").disabled); assert.equal(laterStreams, 1);
  assert.ok(get<HTMLSelectElement>("entity").options.length > 0);
  console.log(JSON.stringify({ earlyMainStreams: streams, originalBlobTransferred: true, localizedEncodingRefusal: true, ifc4x3MainStreams: laterStreams, ifc4x3Entities: get<HTMLSelectElement>("entity").options.length }));
} finally { clearTimeout(timer); Object.defineProperty(globalThis, "Worker", { configurable: true, value: oldWorker }); dom.window.close(); }
