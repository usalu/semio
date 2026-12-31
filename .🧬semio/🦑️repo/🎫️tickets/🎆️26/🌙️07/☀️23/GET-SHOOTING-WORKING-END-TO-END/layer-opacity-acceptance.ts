import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { type Page } from "playwright";
import { strict as assert } from "node:assert";
import { join } from "node:path";
import { mkdir, readFile, writeFile } from "node:fs/promises";

const [url] = process.argv.slice(2);
if (!url) throw new Error("Usage: layer-opacity-acceptance.ts <base-url>");
const out = join(import.meta.dir, "🗑️generated", "layer-opacity");
await mkdir(out, { recursive: true });

const vertices = [
  -1,-1,-1, 1,-1,-1, 1,1,-1, -1,1,-1,
  -1,-1,1, 1,-1,1, 1,1,1, -1,1,1,
];
const faces = [0,2,1,0,3,2,4,5,6,4,6,7,0,1,5,0,5,4,3,7,6,3,6,2,0,4,7,0,7,3,1,2,6,1,6,5];
const positions = Float32Array.from(faces.flatMap(i => vertices.slice(i * 3, i * 3 + 3)));
const bin = Buffer.from(positions.buffer);
const gltf = {
  asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0, 1] }],
  nodes: [
    { name: "Translucent", mesh: 0, extras: { layer: "Translucent" }, translation: [-0.5, 0, 0] },
    { name: "Opaque", mesh: 1, extras: { layer: "Opaque" }, translation: [0.5, 0, 0] },
  ],
  meshes: [{ primitives: [{ attributes: { POSITION: 0 }, material: 0 }] }, { primitives: [{ attributes: { POSITION: 0 }, material: 1 }] }],
  materials: [
    { pbrMetallicRoughness: { baseColorFactor: [1, 0, 0, 0.25], metallicFactor: 0, roughnessFactor: 1 }, alphaMode: "BLEND", doubleSided: true },
    { pbrMetallicRoughness: { baseColorFactor: [0, 0, 1, 1], metallicFactor: 0, roughnessFactor: 1 }, doubleSided: true },
  ],
  buffers: [{ byteLength: bin.length }], bufferViews: [{ buffer: 0, byteOffset: 0, byteLength: bin.length, target: 34962 }],
  accessors: [{ bufferView: 0, componentType: 5126, count: positions.length / 3, type: "VEC3", min: [-1, -1, -1], max: [1, 1, 1] }],
};
const json = Buffer.from(JSON.stringify(gltf));
const jsonLength = (json.length + 3) & ~3, binLength = (bin.length + 3) & ~3;
const glb = Buffer.alloc(12 + 8 + jsonLength + 8 + binLength);
glb.write("glTF", 0); glb.writeUInt32LE(2, 4); glb.writeUInt32LE(glb.length, 8);
glb.writeUInt32LE(jsonLength, 12); glb.write("JSON", 16); glb.fill(0x20, 20, 20 + jsonLength); json.copy(glb, 20);
const binHeader = 20 + jsonLength; glb.writeUInt32LE(binLength, binHeader); glb.write("BIN\0", binHeader + 4); bin.copy(glb, binHeader + 8);
const fixture = join(out, "layered.glb"); await writeFile(fixture, glb);

const browser = await launchBrowserV1({ headless: true, ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}), args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, acceptDownloads: true, locale: "en-US" });
await page.addInitScript(() => { Object.assign(window, { showOpenFilePicker: undefined, showSaveFilePicker: undefined }); });
const errors: string[] = []; page.on("pageerror", error => errors.push(error.message));
const selector = ".semio-icon-render-host img";
async function preview() {
  return page.locator(selector).first().evaluate(async (element) => { const image = element as HTMLImageElement; await image.decode(); return image.src; });
}
async function change(action: () => Promise<void>) {
  const before = await preview(); await action();
  await page.waitForFunction(({ selector, before }) => { const img = document.querySelector<HTMLImageElement>(selector); return !!img && img.src !== before && img.complete && img.naturalWidth > 0; }, { selector, before }, { timeout: 30000 });
  return preview();
}
async function exported(name: string) {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const download = page.waitForEvent("download", { timeout: 30000 });
  await page.getByText("Export Active Shot", { exact: true }).click();
  const path = join(out, name + ".svg"); await (await download).saveAs(path);
  return readFile(path, "utf8");
}
async function inspect(source: string) {
  return page.evaluate(text => {
    const doc = new DOMParser().parseFromString(text, "image/svg+xml");
    if (doc.documentElement.localName !== "svg" || doc.querySelector("parsererror")) throw new Error("Invalid SVG");
    return [...doc.querySelectorAll("path")].map(p => ({ fill: p.getAttribute("fill"), opacity: p.getAttribute("fill-opacity"), d: p.getAttribute("d"), parent: p.parentElement?.id, layer: p.closest("[data-layer]")?.getAttribute("data-layer") }));
  }, source);
}
try {
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 }); assert(response?.ok());
  await page.getByRole("menuitem", { name: "File", exact: true }).waitFor({ timeout: 120000 });
  await page.locator(selector).first().waitFor({ state: "visible", timeout: 120000 });
  await preview();
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
  await page.getByText("Import 3D model…", { exact: true }).click(); await (await chooser).setFiles(fixture);
  await page.getByRole("button", { name: "Artifact", exact: true }).click();
  await page.getByText("layered", { exact: true }).waitFor({ timeout: 30000 });
  await page.getByRole("button", { name: "Inspection", exact: true }).click();
  const trans = page.getByRole("checkbox", { name: "Translucent", exact: true });
  const opaque = page.getByRole("checkbox", { name: "Opaque", exact: true });
  await trans.waitFor({ timeout: 30000 }); await opaque.waitFor({ timeout: 30000 });
  await page.waitForFunction(selector => { const image = document.querySelector<HTMLImageElement>(selector); return !!image?.src.startsWith("data:image/svg+xml") && decodeURIComponent(image.src.slice(image.src.indexOf(",") + 1)).includes('data-layer="Translucent"'); }, selector, { timeout: 30000 });
  const all = await exported("all"); const allInfo = await inspect(all);
  const allPreview = await preview(); console.log("PREVIEW", allPreview.slice(0, 60));
  console.log("ALL", JSON.stringify(allInfo));
  const before = await preview();
  const withoutPreview = await change(async () => { await trans.click(); });
  const without = await exported("without-translucent");
  console.log("WITHOUT", JSON.stringify(await inspect(without)));
  assert.notEqual(await preview(), before, "Excluding a layer did not update preview");
  assert.notEqual(without, all, "Excluding a layer did not update export");
  assert(!(await inspect(without)).some(path => path.layer === "Translucent"), "Excluded layer remains in exported drawing");
  await change(async () => { await trans.click(); });
  const cut = page.getByRole("combobox", { name: "Cut plane", exact: true });
  await change(async () => { await cut.click(); await page.getByRole("option", { name: "Vertical cut along X", exact: true }).click(); });
  const sectionAll = await exported("section-all");
  const sectionWithoutPreview = await change(async () => { await trans.click(); });
  const sectionWithout = await exported("section-without-translucent");
  console.log("SECTION", JSON.stringify({ all: await inspect(sectionAll), without: await inspect(sectionWithout) }));
  assert.notEqual(sectionWithout, sectionAll, "Excluding a layer did not update section export");
  const cutAll = await inspect(sectionAll), cutWithout = await inspect(sectionWithout);
  assert(cutAll.some(path => path.layer === "Translucent" && path.parent?.startsWith("section-fills")), "Expected a translucent section face");
  assert(cutAll.some(path => path.layer === "Opaque" && path.parent?.startsWith("section-fills")), "Expected an opaque section face");
  assert(!cutWithout.some(path => path.layer === "Translucent"), "Excluded layer remains in section output");
  const alpha = (paths: Awaited<ReturnType<typeof inspect>>, layer: string, section: string) => {
    const fills = paths.filter(path => path.layer === layer && path.parent?.startsWith(section) && path.fill);
    assert(fills.length, `Missing ${layer} ${section} fills`);
    return fills.map(path => path.opacity === null ? 1 : Number(path.opacity));
  };
  assert(alpha(allInfo, "Translucent", "fills").every(value => Math.abs(value - 0.25) < 1e-6), "BLEND material alpha must survive SVG export");
  assert(alpha(allInfo, "Opaque", "fills").every(value => value === 1), "Opaque material must remain opaque");
  assert(alpha(cutAll, "Translucent", "section-fills").every(value => Math.abs(value - 0.25) < 1e-6), "BLEND alpha must survive section export");
  assert(allPreview.startsWith("data:image/svg+xml"), "Expected SVG preview");
  const previewInfo = await inspect(decodeURIComponent(allPreview.slice(allPreview.indexOf(",") + 1)));
  assert(alpha(previewInfo, "Translucent", "fills").every(value => Math.abs(value - 0.25) < 1e-6), "BLEND alpha must survive preview");
  for (const [label, source] of [["whole", withoutPreview], ["section", sectionWithoutPreview]] as const) {
    assert(source.startsWith("data:image/svg+xml"), `Expected SVG ${label} preview`);
    const paths = await inspect(decodeURIComponent(source.slice(source.indexOf(",") + 1)));
    assert(!paths.some(path => path.layer === "Translucent"), `Excluded layer remains in ${label} preview`);
    assert(paths.some(path => path.layer === "Opaque"), `Remaining layer absent from ${label} preview`);
  }
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ result: "pass" }));
} catch (error) {
  await page.screenshot({ path: join(out, "failure.png") }).catch(() => {});
  console.error("LAYER ELEMENTS", await page.locator("text=Translucent").evaluateAll(nodes => nodes.map(n => n.outerHTML + "\nPARENT " + n.parentElement?.outerHTML.slice(0, 3000))).catch(() => []));
  console.error("PAGE", (await page.locator("body").innerText().catch(() => "")).slice(0, 10000), "ERRORS", errors);
  throw error;
} finally { await browser.close(); }
