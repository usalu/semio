import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { JSDOM } from "jsdom";
import { jsdomAssets } from "./ifc-jsdom-assets.ts";

const assets = await jsdomAssets();
const WorkerRuntime = globalThis.Worker;
const source = resolve(process.env.IFC_MEASUREMENT_TEST_WORKER!);
assert.ok(source.endsWith("edition-worker.js"));
const dom = new JSDOM(assets.html, { url: "http://localhost/", pretendToBeVisual: true });
const win = dom.window;
const workers: Worker[] = [];
class IfcWorker extends WorkerRuntime {
  constructor() {
    super(source, { smol: true });
    workers.push(this);
  }
}
for (const name of ["window","document","navigator","HTMLElement","HTMLInputElement","HTMLSelectElement","HTMLCanvasElement","HTMLDialogElement","Element","Event","CustomEvent","Option","localStorage"]) {
  Object.defineProperty(globalThis, name, { configurable: true, value: (win as any)[name] });
}
Object.assign(globalThis, { devicePixelRatio: 1, requestAnimationFrame: () => 1, cancelAnimationFrame: () => {} });
Object.defineProperty(globalThis, "Worker", { configurable: true, value: IfcWorker });
const part = join(import.meta.dirname, "🗑️generated", "ifc-context-measurement-inputs");
const get = <T extends HTMLElement>(id: string) => {
  const item = win.document.getElementById(id);
  assert.ok(item, id);
  return item as T;
};
const input = get<HTMLInputElement>("file");
const language = get<HTMLSelectElement>("language");
const measure = get<HTMLButtonElement>("measure");
const expires = Date.now() + 10_000;
async function load(filename: string): Promise<void> {
  const source = new File([await readFile(join(part, filename))], filename);
  Object.defineProperty(input, "files", { configurable: true, value: [source] });
  input.dispatchEvent(new win.Event("change", { bubbles: true }));
  while (get("document-filename").textContent !== filename || get<HTMLButtonElement>("export").disabled) {
    if (Date.now() > expires) throw Error(filename + ": " + get("status").textContent);
    await new Promise(resolve => setTimeout(resolve, 5));
  }
}
function select(value: string) {
  language.value = value;
  language.dispatchEvent(new win.Event("change", { bubbles: true }));
}
function explanation() {
  const id = measure.getAttribute("aria-describedby");
  assert.ok(id, "disabled Measure must expose its explanation");
  const hint = get(id);
  assert.equal(hint.hidden, false);
  assert.equal(hint.getAttribute("role"), "status");
  return hint.textContent;
}
try {
  const entry = await import(assets.entry);
  select("en");
  entry.activateIfcEditor();
  assert.equal(measure.disabled, true);
  assert.equal(measure.hasAttribute("aria-describedby"), false);
  await load("ifc4-mixed-frames.ifc");
  assert.equal(measure.disabled, true);
  assert.equal(explanation(), "To measure distances, the editor needs verified project length units and a shared geometry context.");
  select("de");
  assert.equal(explanation(), "Für Abstandsmessungen sind bestätigte Projektlängeneinheiten und ein gemeinsamer Geometriekontext erforderlich.");
  await load("ifc2x3-model-and-plan.ifc");
  assert.equal(measure.disabled, false);
  assert.equal(measure.hasAttribute("aria-describedby"), false);
  console.log("localized measurement guidance follows the accepted preview");
} finally {
  for (const worker of workers) worker.terminate();
  win.close();
}
