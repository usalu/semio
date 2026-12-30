import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { JSDOM } from "jsdom";
import { jsdomAssets } from "./ifc-jsdom-assets.ts";

const assets = await jsdomAssets();
const dom = new JSDOM(assets.html, { url: "http://localhost/", pretendToBeVisual: true });
const win = dom.window;
for (const key of ["window", "document", "navigator", "HTMLElement", "HTMLInputElement", "HTMLSelectElement", "HTMLCanvasElement", "Event", "CustomEvent", "Option", "localStorage"]) Object.defineProperty(globalThis, key, { configurable: true, value: (win as any)[key] ?? (key === "window" ? win : undefined) });
Object.assign(globalThis, { devicePixelRatio: 1, requestAnimationFrame: () => 1, cancelAnimationFrame: () => {} });
const get = <T extends HTMLElement>(id: string) => { const element = win.document.getElementById(id); if (!element) throw Error("missing " + id); return element as T; };
const controller = new AbortController(), timer = setTimeout(() => controller.abort(), 8000);
const wait = async (check: () => boolean) => { while (!check()) { if (controller.signal.aborted) throw Error("status timeout"); await new Promise(resolve => setTimeout(resolve, 10)); } };
try {
  const entry = await import(assets.entry);
  const language = get<HTMLSelectElement>("language");
  language.value = "de"; language.dispatchEvent(new win.Event("change", { bubbles: true })); entry.activateIfcEditor();
  const bytes = await readFile(join(import.meta.dirname, "🗑️generated/ifc-zip-leading-bom-v2/bom-flagged-raw.ifczip"));
  const file = get<HTMLInputElement>("file");
  Object.defineProperty(file, "files", { configurable: true, value: [new File([bytes], "bom.ifczip", { type: "application/zip" })] });
  file.dispatchEvent(new win.Event("change", { bubbles: true }));
  await wait(() => get("status").textContent?.startsWith("IFCZIP konnte nicht geöffnet werden") === true);
  const observed = get("status").textContent ?? "";
  console.log(JSON.stringify({ locale: "de", status: observed }));
  assert.ok(!observed.includes("filename starts with U+FEFF"), "German public status must localize its reason");
} finally { clearTimeout(timer); dom.window.close(); }
