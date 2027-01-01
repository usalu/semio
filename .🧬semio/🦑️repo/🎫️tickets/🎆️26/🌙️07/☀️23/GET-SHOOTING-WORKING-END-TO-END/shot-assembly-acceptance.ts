import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import exactCube from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json";
import exactTetrahedron from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-tetrahedron.json";
import exactSphere from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json";
import { SphereGeometry } from "three";
import { strict as assert } from "node:assert";
import { join } from "node:path";
import { mkdir, readFile } from "node:fs/promises";

const [url, mode] = process.argv.slice(2);
assert(url, "Usage: shot-assembly-acceptance.ts <base-url>");
const polyhedron = mode === "--polyhedron";
const analytic = mode === "--brep" || polyhedron;
const round = mode === "--spheres";
const out = join(import.meta.dir, "🗑️generated", round ? "shot-spheres" : polyhedron ? "shot-polyhedron" : "shot-assembly");
await mkdir(out, { recursive: true });

const source = [
  { name: "Assembly left", layer: "Left faces", x: -3 },
  { name: "Assembly right", layer: "Right faces", x: 3 },
];
const solid = { name: "Analytic solid", layer: "Analytic faces", x: 0 };
const coincident = { name: "Coincident mesh", layer: "Coincident faces", x: 0 };
const cutter = { name: "Assembly cutter", layer: "Cutter faces", x: source[0]!.x };
const roundStock = { name: "Spherical stock", layer: "Spherical stock faces", x: -0.5 };
const roundTool = { name: "Spherical tool", layer: "Spherical tool faces", x: 0.5 };
const roundOpposite = { name: "Opposite spherical tool", layer: "Opposite spherical tool faces", x: -1.75 };

/** 🧊️ Builds one closed, named test body in its own GLB. */
function modelGlb(part: typeof source[number]): Buffer {
  const spherical = part === roundStock || part === roundTool || part === roundOpposite;
  const exact = part === solid || spherical;
  const unit = part === solid || part === coincident;
  const tetrahedron = unit && polyhedron;
  const topology = spherical ? exactSphere : tetrahedron ? exactTetrahedron : exactCube;
  const vertices = unit ? topology.vertices.flatMap(({ position }) => position) : [-1,-1,-1, 1,-1,-1, 1,1,-1, -1,1,-1, -1,-1,1, 1,-1,1, 1,1,1, -1,1,1];
  const faces = tetrahedron
    ? exactTetrahedron.faces.flatMap(({ outer }) => exactTetrahedron.loops[outer]!.coedges.map(({ edge, forward }) => {
        const { start, end } = exactTetrahedron.edges[edge]!;
        return forward ? start : end;
      }))
    : [0,2,1,0,3,2,4,5,6,4,6,7,0,1,5,0,5,4,3,7,6,3,6,2,0,4,7,0,7,3,1,2,6,1,6,5];
  let positions: Float32Array;
  if (spherical) {
    const indexed = new SphereGeometry(1, 8, 4);
    const triangles = indexed.toNonIndexed();
    positions = Float32Array.from(triangles.getAttribute("position").array);
    indexed.dispose();
    triangles.dispose();
  } else {
    positions = Float32Array.from(faces.flatMap((index) => vertices.slice(index * 3, index * 3 + 3)));
  }
  const mesh = Buffer.from(positions.buffer);
  const payload = exact ? Buffer.from(JSON.stringify(topology)) : Buffer.alloc(0);
  const byteLength = mesh.length + payload.length;
  const bin = Buffer.concat([mesh, payload, Buffer.alloc((4 - byteLength % 4) % 4)]);
  const views = [{ buffer: 0, byteLength: mesh.length, target: 34962 }, ...(exact ? [{ buffer: 0, byteOffset: mesh.length, byteLength: payload.length }] : [])];
  const document = {
    asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }],
    nodes: [{ name: part.name, mesh: 0, translation: [part.x, 0, 0], extras: { layer: part.layer } }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }],
    buffers: [{ byteLength }], bufferViews: views,
    accessors: [{ bufferView: 0, componentType: 5126, count: positions.length / 3, type: "VEC3", min: unit ? [0, 0, 0] : [-1, -1, -1], max: tetrahedron ? [3, 2, 2] : [1, 1, 1] }],
    ...(exact ? { extensionsUsed: ["SEMIO_brep"], extensions: { SEMIO_brep: { bufferView: 1 } } } : {}),
  };
  const json = Buffer.from(JSON.stringify(document));
  const padded = (json.length + 3) & ~3;
  const glb = Buffer.alloc(28 + padded + bin.length);
  glb.write("glTF", 0); glb.writeUInt32LE(2, 4); glb.writeUInt32LE(glb.length, 8);
  glb.writeUInt32LE(padded, 12); glb.write("JSON", 16); glb.fill(0x20, 20, 20 + padded); json.copy(glb, 20);
  const header = 20 + padded;
  glb.writeUInt32LE(bin.length, header); glb.write("BIN\0", header + 4); bin.copy(glb, header + 8);
  return glb;
}

const browser = await launchBrowserV1({ headless: true, ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}), args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, acceptDownloads: true, locale: "en-US" });
await page.addInitScript(() => { Object.assign(window, { showOpenFilePicker: undefined, showSaveFilePicker: undefined }); });
const errors: string[] = [];
page.on("pageerror", (error) => errors.push(error.message));
const image = ".semio-icon-render-host img";
const fileMenu = () => page.getByRole("menuitem", { name: "File", exact: true });

async function ready() {
  await fileMenu().waitFor({ timeout: 120000 });
  await page.locator(image).first().waitFor({ state: "visible", timeout: 120000 });
  await page.locator(image).first().evaluate(async (element: HTMLImageElement) => { await element.decode(); });
}

async function drawing(layers: string[], absent: string[] = [], opacity?: { layer: string; value: string }, section?: boolean) {
  await page.waitForFunction(({ image, layers, absent, opacity, section }) => {
    const picture = document.querySelector<HTMLImageElement>(image);
    if (!picture?.src.startsWith("data:image/svg+xml") || !picture.complete || picture.naturalWidth === 0) return false;
    const xml = decodeURIComponent(picture.src.slice(picture.src.indexOf(",") + 1));
    const svg = new DOMParser().parseFromString(xml, "image/svg+xml");
    const faces = (layer: string) => [...svg.querySelectorAll(`#fills [data-layer="${layer}"] path`)];
    return layers.every((layer) => faces(layer).length > 0) && absent.every((layer) => faces(layer).length === 0)
      && (!opacity || (faces(opacity.layer).length > 0 && faces(opacity.layer).every((path) => Number(path.getAttribute("fill-opacity") ?? "1") === Number(opacity.value))))
      && (section === undefined || Boolean(svg.querySelector("#section-fills path")) === section);
  }, { image, layers, absent, opacity, section }, { timeout: 30000 });
}

async function changedDrawing(previous: string | null) {
  await page.waitForFunction(({ image, previous }) => {
    const current = document.querySelector<HTMLImageElement>(image);
    return current?.complete && current.naturalWidth > 0 && current.getAttribute("src") !== previous;
  }, { image, previous }, { timeout: 30000 });
}

async function sceneAppearance(label: string, opacity: number, highlighted = false) {
  await page.waitForFunction(({ label, opacity, highlighted }) => {
    const world = document.querySelector("[data-world-geometry-revision][data-instances-json][data-selection-json]");
    const instances = JSON.parse(world?.getAttribute("data-instances-json") ?? "[]") as { label?: string; opacity?: number; highlighted?: boolean }[];
    return instances.some(instance => instance.label === label && (instance.opacity ?? 1) === opacity && (instance.highlighted === true) === highlighted);
  }, { label, opacity, highlighted }, { timeout: 30000 });
}

function controls(name: string) {
  return page.getByRole("treeitem").filter({ has: page.getByText(name, { exact: true }) })
    .filter({ has: page.getByRole("checkbox", { name: "Include in drawing", exact: true }) }).last();
}

async function importModel(part: typeof source[number]) {
  await fileMenu().click();
  const picker = page.waitForEvent("filechooser", { timeout: 30000 });
  await page.getByText("Import 3D model…", { exact: true }).click();
  await (await picker).setFiles({
    name: `${part.name}.glb`, mimeType: "model/gltf-binary", buffer: modelGlb(part),
  });
  await drawing([part.layer]);
}

async function openInspection(control: ReturnType<typeof page.getByRole>) {
  if (!await control.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
}

async function startAssembly() {
  const selection = page.getByRole("combobox", { name: "Model selection", exact: true });
  await openInspection(selection);
  await selection.click();
  await page.getByRole("option", { name: "Choose models for this shot", exact: true }).click();
}

try {
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 }); assert(response?.ok());
  await ready();
  const models = round ? [roundStock, roundTool, roundOpposite] : analytic ? [solid] : mode === "--cutters" ? [...source, cutter] : source;
  for (const part of models) await importModel(part);
  if (round) {
    await startAssembly();
    const include = (name: string) => controls(name).getByRole("checkbox", { name: "Include in drawing", exact: true });
    await include(roundOpposite.name).uncheck();
    await include(roundStock.name).check();
    await include(roundTool.name).check();
    await drawing([roundStock.layer, roundTool.layer]);
    const combined = await page.locator(image).first().getAttribute("src");
    await controls(roundTool.name).getByRole("combobox", { name: "Contribution", exact: true }).click();
    await page.getByRole("option", { name: "Cutter", exact: true }).click();
    await sceneAppearance(roundTool.name, 0.35, true);
    await changedDrawing(combined);
    await drawing([roundStock.layer]);
    await include(roundOpposite.name).check();
    await drawing([roundStock.layer, roundOpposite.layer]);
    const withOppositeSubject = await page.locator(image).first().getAttribute("src");
    await controls(roundOpposite.name).getByRole("combobox", { name: "Contribution", exact: true }).click();
    await page.getByRole("option", { name: "Cutter", exact: true }).click();
    await changedDrawing(withOppositeSubject);
    await drawing([roundStock.layer]);
    await fileMenu().click();
    const download = page.waitForEvent("download", { timeout: 30000 });
    await page.getByText("Export Active Shot", { exact: true }).click();
    const output = join(out, "spheres.svg");
    await (await download).saveAs(output);
    assert((await readFile(output, "utf8")).includes(`data-layer="${roundStock.layer}"`));
    await page.reload({ waitUntil: "domcontentloaded" });
    await ready();
    await sceneAppearance(roundTool.name, 0.35, true);
    await sceneAppearance(roundOpposite.name, 0.35, true);
    await drawing([roundStock.layer]);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ cases: ["import analytic spheres", "transverse sphere cutter", "opposed spherical cutters", "export and reload"] }));
  } else if (analytic) {
    await fileMenu().click();
    const download = page.waitForEvent("download", { timeout: 30000 });
    await page.getByText("Export Active Shot", { exact: true }).click();
    const output = join(out, "brep.svg");
    await (await download).saveAs(output);
    const svg = await readFile(output, "utf8");
    assert(svg.includes(`data-layer="${solid.layer}"`));
    assert(svg.includes('id="visible-lines"'));
    if (polyhedron) {
      const plane = page.getByRole("combobox", { name: "Cut plane", exact: true });
      await openInspection(plane);
      await plane.click();
      await page.getByRole("option", { name: "Vertical cut along X", exact: true }).click();
      await page.getByRole("combobox", { name: "Hatch", exact: true }).click();
      await page.getByRole("option", { name: "Solid", exact: true }).click();
      await drawing([solid.layer], [], undefined, true);
    }
    await page.reload({ waitUntil: "domcontentloaded" });
    await ready();
    await drawing([solid.layer], [], undefined, polyhedron || undefined);
    if (polyhedron) {
      const clear = page.getByRole("button", { name: "Remove cut", exact: true });
      await openInspection(clear);
      await clear.click();
      await drawing([solid.layer], [], undefined, false);
    }
    await importModel(coincident);
    const remote = source[1]!;
    await importModel(remote);
    await startAssembly();
    const inclusion = (name: string) => controls(name).getByRole("checkbox", { name: "Include in drawing", exact: true });
    await inclusion(coincident.name).check();
    await inclusion(solid.name).check();
    await controls(solid.name).getByRole("combobox", { name: "Contribution", exact: true }).click();
    await page.getByRole("option", { name: "Cutter", exact: true }).click();
    await drawing([remote.layer], [coincident.layer, solid.layer]);
    await fileMenu().click();
    const cutDownload = page.waitForEvent("download", { timeout: 30000 });
    await page.getByText("Export Active Shot", { exact: true }).click();
    const cutOutput = join(out, "brep-cutter.svg");
    await (await cutDownload).saveAs(cutOutput);
    const cut = await readFile(cutOutput, "utf8");
    assert(cut.includes(`data-layer="${remote.layer}"`));
    for (const layer of [coincident.layer, solid.layer]) assert(!cut.includes(`data-layer="${layer}"`));
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ cases: ["full analytic GLB import", "B-rep SVG export", "persisted analytic GLB reload", ...(polyhedron ? ["analytic tetrahedron cutter preview and export", "solid section and reload"] : ["analytic box cutter preview and export"])] }));
  } else {
    await startAssembly();
    if (mode === "--cutters") {
      const inclusion = (name: string) => controls(name).getByRole("checkbox", { name: "Include in drawing", exact: true });
      const contribution = controls(cutter.name).getByRole("combobox", { name: "Contribution", exact: true });
      await inclusion(source[0]!.name).check();
      await inclusion(source[1]!.name).check();
      await contribution.click();
      await page.getByRole("option", { name: "Cutter", exact: true }).click();
      await sceneAppearance(cutter.name, 0.35, true);
      await drawing([source[1]!.layer], [source[0]!.layer, cutter.layer]);
      await fileMenu().click();
      const download = page.waitForEvent("download", { timeout: 30000 });
      await page.getByText("Export Active Shot", { exact: true }).click();
      const output = join(out, "cutter.svg");
      await (await download).saveAs(output);
      const exported = await readFile(output, "utf8");
      assert(exported.includes(`data-layer="${source[1]!.layer}"`));
      for (const layer of [source[0]!.layer, cutter.layer]) assert(!exported.includes(`data-layer="${layer}"`));
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready();
      await sceneAppearance(cutter.name, 0.35, true);
      await drawing([source[1]!.layer], [source[0]!.layer, cutter.layer]);
      if (!await contribution.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
      await inclusion(cutter.name).uncheck();
      await drawing(source.map(({ layer }) => layer), [cutter.layer]);
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ cases: ["select cutter", "cutter guide and reload", "subtract stock", "export cut", "restore cut on reload", "exclude cutter"] }));
    } else {
      const left = controls(source[0].name).getByRole("checkbox", { name: "Include in drawing", exact: true });
      await left.check();
      await drawing(source.map(({ layer }) => layer));
      const alpha = controls(source[1].name).getByRole("spinbutton", { name: "Face opacity", exact: true });
      await alpha.fill("0.375");
      await alpha.press("Tab");
      await sceneAppearance(source[1]!.name, 0.375);
      await drawing(source.map(({ layer }) => layer), [], { layer: source[1].layer, value: "0.375" });
      const order = (name: string) => controls(name).getByRole("spinbutton", { name: "Drawing order", exact: true });
      const leftOrder = order(source[0].name), rightOrder = order(source[1].name);
      assert.equal(await leftOrder.inputValue(), "2");
      await leftOrder.fill("1");
      await leftOrder.press("Tab");
      await rightOrder.and(page.locator('input[value="2"]')).waitFor({ timeout: 30000 });
      assert.equal(await leftOrder.inputValue(), "1");
      await fileMenu().click();
      const download = page.waitForEvent("download", { timeout: 30000 });
      await page.getByText("Export Active Shot", { exact: true }).click();
      const output = join(out, "assembly.svg");
      await (await download).saveAs(output);
      const exported = await readFile(output, "utf8");
      for (const { layer } of source) assert(exported.includes(`data-layer="${layer}"`), `Export omitted ${layer}`);
      assert(exported.includes('fill-opacity="0.375"'), "Export omitted the authored source opacity");
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready();
      await sceneAppearance(source[1]!.name, 0.375);
      await drawing(source.map(({ layer }) => layer), [], { layer: source[1].layer, value: "0.375" });
      if (!await leftOrder.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
      assert.equal(await leftOrder.inputValue(), "1");
      assert.equal(await rightOrder.inputValue(), "2");
      const reset = controls(source[1].name).getByRole("button", { name: "Reset face opacity", exact: true });
      await reset.press("Enter");
      await reset.waitFor({ state: "hidden" });
      await sceneAppearance(source[1].name, 1);
      await drawing(source.map(({ layer }) => layer), [], { layer: source[1].layer, value: "1" });
      await left.uncheck();
      await drawing([source[1].layer], [source[0].layer], { layer: source[1].layer, value: "1" });
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready();
      await drawing([source[1].layer], [source[0].layer], { layer: source[1].layer, value: "1" });
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ cases: ["combined preview", "source opacity", "source order and reload", "combined export", "reset source opacity", "source exclusion", "reload"] }));
    }
  }
} catch (error) {
  const state = await page.evaluate(selector => {
    const picture = document.querySelector<HTMLImageElement>(selector);
    const layers = new Set<string>();
    const source = picture?.getAttribute("src") ?? "";
    if (source.startsWith("data:image/svg+xml") && picture?.naturalWidth) {
      const xml = decodeURIComponent(source.slice(source.indexOf(",") + 1));
      const svg = new DOMParser().parseFromString(xml, "image/svg+xml");
      for (const layer of svg.querySelectorAll("[data-layer]")) layers.add(layer.getAttribute("data-layer") ?? "");
    }
    const controls = [...document.querySelectorAll('[role="combobox"]')].filter(node => node.getClientRects().length > 0);
    return { previewWidth: picture?.naturalWidth ?? 0, svgLayers: [...layers], controls: controls.map(node => node.getAttribute("aria-label")) };
  }, image).catch(() => undefined);
  console.error(JSON.stringify({ case: mode ?? "--assembly", state, errors }));
  throw error;
} finally { await browser.close(); }
