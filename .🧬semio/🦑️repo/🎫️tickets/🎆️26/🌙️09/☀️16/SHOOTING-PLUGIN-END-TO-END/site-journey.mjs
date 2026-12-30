/** 🧭️ Live journeys against the published Shooting site: `bun site-journey.mjs <origin> <served folder> [journeys, e.g. 1,4,9]`. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { gzipSync } from "node:zlib";
import { unzipSync } from "fflate";
import sharp from "sharp";
import { BOOT_PROGRESS_LANGUAGES, BOOT_READY_SHELL } from "../../../../../../../🧰️framework/🔨️modules/🚥️boot-progress/🟦️.ts";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { activate, activeModel, assetBytes, assetRow, attach, button, choose, focusShell, importModel, invoke, mod, modelUrl, openArtifact, openCatalogue, openInspector, page, root, scene, sceneData, shotRow, snapshot, toggle, treeRows, type, waitDocument, waitUntil } from "./shooting-shell-driver.mjs";
import { analyseSvg, checkPhysicalSize, checkPng, modelFacts } from "./drawing-features-checks.mjs";
import inlineDuplicate from "./inline-duplicate.json" with { type: "json" };

const [origin, folder, only] = process.argv.slice(2);
assert.ok(origin && folder, "usage: site-journey.mjs <origin> <served folder> [journeys]");
const workspace = findWorkspaceRoot();
const output = process.env.SEMIO_SITE_JOURNEY_OUTPUT ?? join(import.meta.dir, "🗑️generated", "site-journey");
const models = join(output, "models");
await mkdir(models, { recursive: true });
const changeLimit = Number(process.env.SEMIO_SITE_CHANGE_LIMIT_MS ?? 10_000);
const editor = "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const source = path => readFile(join(workspace, path), "utf8");

const L = Object.fromEntries([...(await source(`${editor}/🗣️terminology/🦀️.rs`)).matchAll(/^\s*(\w+): native_en ("(?:\\.|[^"\\])*"), native_de ("(?:\\.|[^"\\])*")/gm)].map(([, id, en, de]) => [id, { en: JSON.parse(en), de: JSON.parse(de) }]));
const manifest = await source(`${editor}/📋️manifest/🦀️.rs`);
const commands = Object.fromEntries([...manifest.matchAll(/\.(?:shell_command|mutation_command)\("(\w+)", LocalizedLabel::native\("([^"]*)", "([^"]*)"\)/g)].map(([, id, en, de]) => [id, { en, de }]));
const chords = Object.fromEntries([...manifest.matchAll(/\.keybinding\("([^"]+)", "(\w+)"\)/g)].map(([, chord, id]) => [id, chord.split(",")[0]]));
const chord = id => {
  assert.ok(chords[id], `the manifest binds no key to ${id}`);
  const parts = chords[id].split("+"), key = parts.pop();
  return [...parts.map(part => ({ mod, shift: "Shift", alt: "Alt" })[part]), key.length === 1 ? parts.includes("shift") ? key.toUpperCase() : key : key[0].toUpperCase() + key.slice(1)].join("+");
};
const standard = JSON.parse(await source(`${editor}/🧪️tests/🧫️fixtures/🧫️standard-views/🔣️.json`)), views = [...standard.views, standard.perspective];
const shared = JSON.parse(await source("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/🔣️.json"));

const write = async (name, bytes, facts = {}) => {
  const file = join(models, name);
  await writeFile(file, bytes);
  return { name, file, bytes, ...facts };
};
const fixture = async (list, name) => {
  const row = shared[list].find(entry => entry.name === name);
  assert.ok(row, `the shared model fixtures have no ${list} row ${name}`);
  return write(name, row.base64 === undefined ? Buffer.from(row.text) : Buffer.from(row.base64, "base64"), row);
};
const houseFile = join(workspace, "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧊️gltf/🏠️house/🏠️house.glb");
const houseBytes = await readFile(houseFile);
const house = { name: "house.glb", file: houseFile, bytes: houseBytes, url: await modelUrl(houseBytes), ...modelFacts(houseBytes) };

const glbJson = bytes => JSON.parse(bytes.subarray(20, 20 + bytes.readUInt32LE(12)).toString("utf8"));
const triangles = bytes => {
  const json = glbJson(bytes);
  return json.meshes.flatMap(mesh => mesh.primitives).filter(primitive => (primitive.mode ?? 4) === 4).reduce((sum, primitive) => sum + json.accessors[primitive.indices ?? primitive.attributes.POSITION].count / 3, 0);
};

/** 🏔️ A wavy height field of about 20 MB, far above what travels inside the document. */
const terrain = async () => {
  const side = 750, positions = new Float32Array((side + 1) ** 2 * 3), indices = new Uint32Array(side ** 2 * 6);
  for (let row = 0, at = 0; row <= side; row++) for (let column = 0; column <= side; column++) {
    const x = column / side * 20, z = row / side * 20;
    positions.set([x, Math.sin(x) * Math.cos(z), z], at);
    at += 3;
  }
  for (let row = 0, at = 0; row < side; row++) for (let column = 0; column < side; column++, at += 6) {
    const a = row * (side + 1) + column, b = a + side + 1;
    indices.set([a, b, a + 1, a + 1, b, b + 1], at);
  }
  const binary = Buffer.concat([Buffer.from(positions.buffer), Buffer.from(indices.buffer)]);
  const json = Buffer.from(JSON.stringify({
    asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0, name: "Terrain" }], meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }],
    accessors: [{ bufferView: 0, componentType: 5126, count: positions.length / 3, type: "VEC3", min: [0, -1, 0], max: [20, 1, 20] }, { bufferView: 1, componentType: 5125, count: indices.length, type: "SCALAR" }],
    bufferViews: [{ buffer: 0, byteOffset: 0, byteLength: positions.byteLength }, { buffer: 0, byteOffset: positions.byteLength, byteLength: indices.byteLength }], buffers: [{ byteLength: binary.length }],
  }));
  const text = Buffer.concat([json, Buffer.alloc((4 - json.length % 4) % 4, 32)]);
  const word = (...values) => Buffer.from(new Uint32Array(values).buffer);
  const bytes = Buffer.concat([Buffer.from("glTF"), word(2, 28 + text.length + binary.length, text.length), Buffer.from("JSON"), text, word(binary.length), Buffer.from("BIN\0"), binary]);
  return write("terrain.glb", bytes, { triangles: side ** 2 * 2, url: await modelUrl(bytes) });
};

const { chromium } = await loadPlaywrightV1(workspace);
const graphics = process.env.SEMIO_SITE_SOFTWARE_GPU || process.platform !== "darwin" ? {} : { args: ["--use-angle=metal", "--ignore-gpu-blocklist", "--enable-gpu"], ignoreDefaultArgs: ["--disable-gpu"] };
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), ...graphics, channel: "chromium" });
let context, traffic, journey;

const watch = (context, host) => {
  const seen = { requests: [], failed: [], foreign: [], console: [], undeclared: [], errors: [], sizes: [] };
  context.on("request", request => {
    const url = new URL(request.url());
    if (/^(https?|wss?):$/.test(url.protocol) && url.host !== host) seen.foreign.push(request.url());
  });
  context.on("requestfailed", request => seen.failed.push(`${request.url()} ${request.failure()?.errorText}`));
  context.on("response", response => { if (response.status() >= 400) seen.failed.push(`${response.url()} ${response.status()}`); });
  context.on("requestfinished", request => {
    if (!request.url().startsWith("http")) return;
    seen.requests.push(new URL(request.url()).pathname);
    seen.sizes.push(request.sizes().then(size => size.responseBodySize + size.responseHeadersSize, () => 0));
  });
  context.on("console", message => {
    if (message.type() === "error") seen.console.push(message.text().slice(0, 600));
    if (/undeclared.?action/i.test(message.text())) seen.undeclared.push(message.text().slice(0, 600));
  });
  context.on("weberror", error => seen.errors.push(error.error().stack ?? error.error().message));
  return seen;
};
const skipTour = async () => {
  const skip = page.getByRole("button", { name: /^(Skip|Überspringen)$/ }).first();
  if (await skip.isVisible()) await skip.click();
};
const ready = async () => {
  await page.waitForFunction(selector => document.documentElement.getAttribute("data-semio-os-error") !== null || !document.getElementById("semio-boot") && document.querySelector(selector) && document.documentElement.getAttribute("data-semio-os-ready") !== null, BOOT_READY_SHELL, { timeout: 180_000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null, "the app reports a boot fault");
};
const open = async ({ locale = "en-US", viewport = { width: 1600, height: 1000 }, touch = false, before } = {}) => {
  await context?.close();
  context = await browser.newContext({ locale, viewport, hasTouch: touch, isMobile: touch, acceptDownloads: true });
  traffic = watch(context, new URL(origin).host);
  if (before) await context.addInitScript(before);
  attach(await context.newPage(), { folder: output });
};
const boot = async options => {
  await open(options);
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await ready();
  await skipTour();
};

const preview = () => page.locator(".semio-icon-render-host").first();
const drawn = async () => {
  const host = preview(), image = host.locator("img");
  return await image.count() && !await host.locator("progress").count() ? image.getAttribute("src") : null;
};
const drawing = (label = "a drawing preview", timeout = 90_000) => waitUntil(label, drawn, timeout, 50);
const decoded = dataUrl => {
  const comma = dataUrl.indexOf(","), payload = dataUrl.slice(comma + 1);
  return dataUrl.slice(0, comma).endsWith(";base64") ? Buffer.from(payload, "base64") : Buffer.from(decodeURIComponent(payload));
};
const inked = async (bytes, what) => {
  const { channels } = await sharp(bytes).flatten({ background: "#ffffff" }).stats();
  journey.expect(channels.some(channel => channel.stdev > 1), `${what} is blank`);
};
/** 📏️ Fails when the drawn content spans less than a quarter of its sheet in both directions. */
const filled = async (bytes, what) => {
  const { data, info } = await sharp(bytes).flatten({ background: "#ffffff" }).greyscale().raw().toBuffer({ resolveWithObject: true });
  let left = info.width, top = info.height, right = 0, bottom = 0;
  for (let at = 0; at < data.length; at += info.channels) if (data[at] < 200) {
    const x = at / info.channels % info.width, y = Math.floor(at / info.channels / info.width);
    left = Math.min(left, x); right = Math.max(right, x); top = Math.min(top, y); bottom = Math.max(bottom, y);
  }
  const span = Math.max((right - left) / info.width, (bottom - top) / info.height);
  journey.expect(span >= 0.25, `${what}: the drawing spans only ${Math.round(Math.max(0, span) * 100)} % of the sheet`);
};
const redrawn = async (label, act, timeout = 90_000) => {
  const before = await drawing(), started = performance.now();
  await act();
  const after = await waitUntil(`the preview to change after ${label}`, async () => {
    const now = await drawn();
    return now && now !== before ? now : null;
  }, timeout, 50);
  const milliseconds = Math.round(performance.now() - started);
  journey.measures[label] = milliseconds;
  journey.expect(milliseconds <= changeLimit, `${label} took ${milliseconds} ms, limit ${changeLimit}`);
  await inked(decoded(after), `the preview after ${label}`);
  await filled(decoded(after), label);
  await sharp(decoded(after)).flatten({ background: "#ffffff" }).resize(400, 400, { fit: "inside" }).png().toFile(join(output, `${journey.id}-step-${label}.png`));
  return after;
};
/** 🔭️ Keeps both views, and measures the share of the 3D view the models fill and of the drawing that panels hide. */
const framed = async name => {
  await page.waitForTimeout(1_500);
  await showsOnly([(await snapshot()).activeAssetId], name);
  await page.screenshot({ path: join(output, `${journey.id}-after-${name}.png`) });
  const box = await page.locator("[data-surface-id] canvas").first().boundingBox();
  const clip = { x: box.x + 320, y: box.y + 120, width: box.width - 400, height: box.height - 220 };
  const cell = 10, columns = Math.floor(clip.width / cell), rows = Math.floor(clip.height / cell);
  const free = await page.evaluate(({ clip, cell, columns, rows }) => Array.from({ length: columns * rows }, (_, at) => document.elementFromPoint(clip.x + (at % columns + 0.5) * cell, clip.y + (Math.floor(at / columns) + 0.5) * cell)?.closest("[data-surface-id]")?.querySelector("canvas") != null), { clip, cell, columns, rows });
  const { data: pixels, info } = await sharp(await page.screenshot({ clip })).removeAlpha().raw().toBuffer({ resolveWithObject: true });
  const cells = free.flatMap((open, at) => {
    if (!open) return [];
    const mean = [0, 0, 0];
    for (let y = 0; y < cell; y++) for (let x = 0; x < cell; x++) for (let part = 0; part < 3; part++) mean[part] += pixels[((Math.floor(at / columns) * cell + y) * info.width + at % columns * cell + x) * 3 + part] / cell ** 2;
    return [mean];
  });
  const ground = [0, 1, 2].map(part => cells.map(mean => mean[part]).sort((a, b) => a - b)[Math.floor(cells.length / 2)]);
  const share = cells.filter(mean => mean.some((value, part) => Math.abs(value - ground[part]) > 10)).length / cells.length;
  journey.measures[`${name} share of 3D view`] = Number(share.toFixed(4));
  journey.expect(share >= 0.02, `the 3D view does not frame ${name}: models fill ${(share * 100).toFixed(2)} % of it`);
  const image = preview().locator("img");
  const hidden = await image.evaluate(node => {
    const box = node.getBoundingClientRect();
    const points = [0.1, 0.3, 0.5, 0.7, 0.9].flatMap(x => [0.1, 0.3, 0.5, 0.7, 0.9].map(y => document.elementFromPoint(box.left + box.width * x, box.top + box.height * y)));
    return points.filter(hit => !node.closest(".semio-icon-render-host").contains(hit)).length / points.length;
  });
  journey.measures[`${name} share of drawing hidden`] = hidden;
  journey.expect(hidden < 0.5, `after ${name}, panels hide ${Math.round(hidden * 100)} % of the drawing preview`);
  const bytes = decoded(await image.getAttribute("src"));
  await sharp(bytes).flatten({ background: "#ffffff" }).resize(400, 400, { fit: "inside" }).png().toFile(join(output, `${journey.id}-drawing-${name}.png`));
};
const keys = async name => {
  await focusShell();
  await page.keyboard.press(name);
};

const downloaded = async act => {
  const pending = page.waitForEvent("download", { predicate: item => item.suggestedFilename() !== "shooting.snapshot.json", timeout: 180_000 });
  pending.catch(() => {});
  const started = performance.now();
  await act();
  const item = await pending, path = join(output, `${journey.id}-${item.suggestedFilename()}`);
  await item.saveAs(path);
  return { name: item.suggestedFilename(), bytes: await readFile(path), milliseconds: Math.round(performance.now() - started) };
};
const chooseFile = async (file, act) => {
  const pending = page.waitForEvent("filechooser", { timeout: 60_000 });
  pending.catch(() => {});
  await act();
  await (await pending).setFiles(file);
};
const says = async (text, what) => journey.expect(await page.getByText(text).first().waitFor({ state: "attached", timeout: 60_000 }).then(() => true, () => false), `${what}: no message "${text}"`);

const activeAsset = document => document.assets.find(asset => asset.id === document.activeAssetId);
const activeShot = document => document.shots.find(shot => shot.id === document.activeShotId);
const addShot = async label => {
  const known = (await snapshot()).shots.length;
  await openCatalogue();
  await activate(treeRows(label, false).first());
  return waitDocument(`a shot from "${label}"`, document => document.shots.length === known + 1);
};
const activateShot = async shot => {
  await openArtifact();
  await shotRow(shot.id).click();
  await waitDocument(`"${shot.label}" to be active`, document => document.activeShotId === shot.id);
};
const activateAsset = async asset => {
  await openArtifact();
  await assetRow(asset.id).click();
  await waitDocument(`"${asset.name}" to be active`, document => document.activeAssetId === asset.id);
};
const eventually = (check, timeout = 15_000) => waitUntil("a state of the 3D view", check, timeout, 100).then(() => true, () => false);
const viewCamera = () => sceneData("viewport-camera-json");
const showsOnly = async (ids, what) => {
  let shown;
  const held = await eventually(async () => isDeepStrictEqual((shown = (await sceneData("instances-json")).map(instance => instance.id)).sort(), [...ids].sort()));
  journey.expect(held, `${what}: the 3D view shows ${shown?.join(", ")}, expected ${ids.join(", ")}`);
};
const direction = pose => {
  const offset = pose.position.map((value, axis) => value - pose.target[axis]);
  return offset.map(value => value / Math.hypot(...offset));
};
const sameCamera = (left, right) => ["position", "target"].every(key => left[key].every((value, axis) => Math.abs(value - right[key][axis]) <= 1e-3 * Math.max(1, Math.hypot(...left.position.map((part, at) => part - left.target[at])))));
/** 🎯️ Fails when the camera the active shot took over does not look the way the 3D view does. */
const takenOver = async (view, what) => {
  const document = await snapshot(), camera = document.savedCameras.find(entry => entry.id === activeShot(document).cameraId)?.camera;
  journey.expect(camera && direction(camera).every((value, axis) => Math.abs(value - direction(view)[axis]) < 0.01), `${what}: the shot took over ${JSON.stringify(camera)}, the 3D view looks through ${JSON.stringify(view)}`);
};
const orbit = async () => {
  const canvas = scene().locator("canvas").first();
  const [x, y, width, height] = await canvas.evaluate(node => {
    const box = node.getBoundingClientRect();
    const host = node.closest("[data-surface-id]");
    const [across, down] = [[0.3, 0.25], [0.75, 0.25]].find(([across, down]) => host.contains(document.elementFromPoint(box.left + box.width * across, box.top + box.height * down))) ?? [0.5, 0.5];
    return [box.left + box.width * across, box.top + box.height * down, box.width, box.height];
  });
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + width * 0.12, y + height * 0.15, { steps: 12 });
  await page.mouse.up();
  await page.waitForTimeout(1_000);
};
const prepare = async () => {
  await boot();
  if (!activeModel(await snapshot(), house)) {
    await importModel(house);
    await waitDocument("house.glb to be active", document => activeModel(document, house));
  }
  let document = await snapshot();
  if (!document.shots.length) document = await addShot(L.svg_rectangle.en);
  if (!activeShot(document)) await activateShot(document.shots[0]);
  await openInspector();
  await choose(L.shot_framing.en, L.shot_framing_fit.en).catch(error => journey.notes.push(`framing could not be set: ${error.message.split("\n")[0]}`));
  await drawing();
};
const sheetOf = shot => ({ width: shot.width, height: shot.height, resolution: shot.resolution ?? 96 });

const checkSvg = async (bytes, shot, what) => {
  const svg = analyseSvg(bytes.toString("utf8"));
  journey.expect(Object.values(svg.sections).some(section => section.paths.length), `${what} holds no path`);
  for (const problem of checkPhysicalSize(svg, sheetOf(shot))) journey.expect(false, `${what}: ${problem}`);
  await inked(bytes, what);
};
const checkPicture = async (bytes, shot, what) => {
  for (const problem of checkPng(bytes, await sharp(bytes).ensureAlpha().raw().toBuffer(), sheetOf(shot))) journey.expect(false, `${what}: ${problem}`);
};
const checkPdf = async (bytes, shots, what) => {
  const { getDocument } = await import("pdfjs-dist/legacy/build/pdf.mjs");
  const task = getDocument({ data: new Uint8Array(bytes) }), pdf = await task.promise;
  journey.expect(pdf.numPages === shots.length, `${what} has ${pdf.numPages} pages for ${shots.length} shots`);
  for (let number = 1; number <= Math.min(pdf.numPages, shots.length); number++) {
    const sheet = await pdf.getPage(number), size = sheet.getViewport({ scale: 1 }), shot = shots[number - 1], points = 72 / (shot.resolution ?? 96);
    journey.expect(Math.abs(size.width - shot.width * points) < 0.5 && Math.abs(size.height - shot.height * points) < 0.5, `${what} page ${number} is ${size.width}x${size.height} pt`);
    journey.expect((await sheet.getOperatorList()).fnArray.length > 10, `${what} page ${number} draws nothing`);
  }
  await task.destroy();
};

const coldLoad = async () => {
  await open();
  const started = performance.now();
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await ready();
  journey.measures.coldMs = Math.round(performance.now() - started);
  await page.waitForLoadState("networkidle");
  journey.measures.requests = traffic.requests.length;
  journey.measures.transferredBytes = (await Promise.all(traffic.sizes)).reduce((sum, size) => sum + size, 0);
  let compressed = 0;
  for (const path of new Set(traffic.requests)) {
    const file = Bun.file(join(folder, decodeURIComponent(path.endsWith("/") ? `${path}index.html` : path)));
    if (await file.exists()) compressed += gzipSync(await file.bytes()).length;
  }
  journey.measures.gzipEstimateBytes = compressed;
  journey.expect(journey.measures.transferredBytes > 0, "nothing was transferred");
  const warm = performance.now();
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  journey.measures.warmMs = Math.round(performance.now() - warm);
  await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 90_000 });
  await page.waitForTimeout(2_000);
  const said = await page.getByText(/is still opening/).allInnerTexts();
  journey.expect(!said.length, `a start nobody touched says: ${said.join(" | ")}`);
  journey.expect(!traffic.failed.length, `failed requests: ${traffic.failed.join(", ")}`);
  journey.expect(!traffic.console.length, `console errors: ${traffic.console.join(" | ")}`);
  journey.expect(!traffic.foreign.length, `requests to another host: ${traffic.foreign.join(", ")}`);
};

const exampleScene = async () => {
  await boot();
  const canvas = page.locator("[data-surface-id] canvas").first();
  await canvas.waitFor({ state: "visible", timeout: 90_000 });
  const box = await canvas.boundingBox();
  journey.expect(box.width > 200 && box.height > 200, `the 3D view is ${box.width}x${box.height}`);
  await inked(await canvas.screenshot(), "the 3D view");
  const image = await drawing("the example's drawing preview");
  await inked(decoded(image), "the example's drawing preview");
  const document = await snapshot();
  journey.expect(document.assets.length && document.shots.length, `the example holds ${document.assets.length} assets and ${document.shots.length} shots`);
};

const imports = async () => {
  await prepare();
  const wanted = [house, await fixture("models", "tri.gltf"), await fixture("models", "house.obj"), await fixture("models", "part.stl"), await fixture("models", "quad.ply")];
  for (const model of [...wanted.slice(1), wanted[0]]) {
    const expected = model.triangles ?? triangles(model.bytes), label = basename(model.file).replace(/\.[^.]+$/, "");
    const known = (await snapshot()).assets.length;
    const posed = await viewCamera();
    await redrawn(`import ${model.name}`, () => chooseFile(model.file, () => keys(chord("importAssetRequest"))));
    const document = await waitDocument(`${model.name} to be active`, next => next.assets.length === known + 1 && activeAsset(next)?.name === label);
    const { url } = activeAsset(document);
    if (url.startsWith("semio-blob:")) journey.expect(url === model.url, `${model.name} is referenced as ${url}, expected ${model.url}`);
    else {
      const stored = assetBytes(activeAsset(document));
      journey.expect(stored.toString("latin1", 0, 4) === "glTF" && triangles(stored) === expected, `${model.name} is stored with ${stored.length ? triangles(stored) : 0} triangles, expected ${expected}`);
    }
    await framed(model.name);
    journey.expect(!sameCamera(posed, await viewCamera()), `importing ${model.name} did not frame the 3D view anew`);
  }
  const big = await terrain();
  await redrawn("import 20 MB", () => chooseFile(big.file, () => keys(chord("importAssetRequest"))), 300_000);
  await says(L.model_kept_in_browser.en.replace("{name}", "terrain"), "20 MB model");
  await page.screenshot({ path: join(output, `${journey.id}-notice-kept.png`) });
  journey.expect(activeAsset(await snapshot())?.url === big.url, "the 20 MB model is not referenced beside the document");
  await framed("terrain.glb");
  const before = await snapshot(), broken = await fixture("refusals", "cut.glb");
  await chooseFile(broken.file, () => keys(chord("importAssetRequest")));
  await says(L.model_damaged.en.replace("{name}", "cut.glb"), "damaged file");
  await page.screenshot({ path: join(output, `${journey.id}-notice-damaged.png`) });
  journey.expect(isDeepStrictEqual((await snapshot()).assets, before.assets), "the damaged file changed the assets");

  const [quad, again] = ["quad", "🏠️house"].map(name => before.assets.findLast(asset => asset.name === name));
  await activateAsset(quad);
  await framed("activated quad");
  await openArtifact();
  await assetRow(again.id).click({ modifiers: [mod] });
  await showsOnly([...new Set([(await snapshot()).activeAssetId, quad.id, again.id])], "two picked assets");
  await activateAsset(again);
  await showsOnly([again.id], "a plain click after picking two");
  await page.waitForTimeout(1_500);
  await openInspector();
  const framedCamera = await viewCamera();
  await redrawn("unrelated edit", () => choose(L.style_preset.en, L.style_hidden_line.en));
  journey.expect(sameCamera(framedCamera, await viewCamera()), "a style edit reframed the 3D view");
  await orbit();
  const orbited = await viewCamera();
  journey.expect(!sameCamera(framedCamera, orbited), "dragging the 3D view did not turn it");
  await redrawn("edit after orbit", () => choose(L.style_preset.en, L.style_line_drawing.en));
  journey.expect(sameCamera(orbited, await viewCamera()), "an edit after the user's orbit reframed the 3D view");
};

const changes = async () => {
  await prepare();
  const useView = chord("useCurrentView"), canvas = page.locator("[data-surface-id] canvas").first(), box = await canvas.boundingBox();
  const still = await canvas.screenshot();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width * 0.75, box.y + box.height * 0.6, { steps: 12 });
  await page.mouse.up();
  await page.waitForTimeout(1_000);
  journey.expect(!still.equals(await canvas.screenshot()), "dragging the 3D view did not turn it");
  const turned = await viewCamera();
  await redrawn("orbit", () => keys(useView));
  await takenOver(turned, "use current view after orbit");
  journey.expect(sameCamera(turned, await viewCamera()), "use current view moved the 3D view");
  for (const view of [...views].sort((a, b) => a.keys.localeCompare(b.keys))) {
    await keys(view.keys);
    await page.waitForTimeout(1_000);
    const seen = await viewCamera();
    await redrawn(`view ${view.keys} ${view.view}`, () => keys(useView));
    await takenOver(seen, `use current view after key ${view.keys}`);
    if (view.direction) journey.expect(direction(seen).every((value, axis) => Math.abs(value - view.direction[axis]) < 1e-3), `key ${view.keys} does not turn the 3D view to ${view.view}: ${JSON.stringify(seen)}`);
  }
  await keys(views.find(view => view.view === "isometric").keys);
  await page.waitForTimeout(1_000);
  await redrawn("isometric again", () => keys(useView));
  await openInspector();
  await redrawn("style", () => choose(L.style_preset.en, L.style_hidden_line.en));
  await redrawn("layer", () => toggle("Roof"));
  await redrawn("resolution", () => type(L.field_resolution.en, 150));
  await redrawn("sheet", () => type(L.field_width_mm.en, 200));
  await redrawn("section", () => choose(L.section_plane.en, L.section_horizontal.en));
  await redrawn("section removed", () => button(L.section_remove.en));
};

const exportsAndCopy = async () => {
  await prepare();
  let document = await snapshot();
  const shot = () => activeShot(document);
  const active = async (extension, act, what) => {
    const file = await downloaded(act);
    journey.measures[`${what} ms`] = file.milliseconds;
    journey.measures[`${what} bytes`] = file.bytes.length;
    journey.expect(file.name === `${shot().label}.${extension}`, `${what} is named ${file.name}`);
    return file.bytes;
  };
  const setFormat = async format => {
    await openInspector();
    if (shot().format !== format) await choose(L.format_select_label.en, L[`format_${format}`].en);
    document = await waitDocument(`format ${format}`, next => activeShot(next)?.format === format);
    await drawing();
  };
  await setFormat("svg");
  await checkSvg(await active("svg", () => keys(chord("exportActiveShot")), "SVG"), shot(), "SVG");
  await setFormat("png");
  await checkPicture(await active("png", () => keys(chord("exportActiveShot")), "PNG"), shot(), "PNG");
  await checkPdf(await active("pdf", () => invoke(commands.exportActiveShotPdf.en), "PDF"), [shot()], "PDF");
  await setFormat("svg");
  await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(origin).origin });
  await keys(chord("copyActiveShot"));
  const copied = await waitUntil("the drawing on the clipboard", () => page.evaluate(async () => {
    const [item] = await navigator.clipboard.read().catch(() => []);
    if (!item?.types.includes("image/png")) return null;
    return { types: item.types, text: await (await item.getType("text/plain")).text(), png: [...new Uint8Array(await (await item.getType("image/png")).arrayBuffer())] };
  }), 60_000);
  journey.expect(copied.text.includes("<svg"), "the clipboard text is not the SVG");
  await inked(Buffer.from(copied.png), "the clipboard picture");
  document = await addShot(L.png_rectangle.en);
  const all = await downloaded(() => keys(chord("exportAllShots")));
  const files = Object.entries(unzipSync(new Uint8Array(all.bytes)));
  journey.expect(all.name.endsWith(".zip") && files.length === document.shots.length, `${all.name} holds ${files.length} files for ${document.shots.length} shots`);
  for (const [name, bytes] of files) {
    const owner = document.shots.find(entry => name === `${entry.label}.${entry.format}`) ?? document.shots.find(entry => name.startsWith(entry.label) && name.endsWith(entry.format));
    journey.expect(owner && bytes.length, `unexpected or empty ZIP entry ${name}`);
    if (owner) await (owner.format === "svg" ? checkSvg : checkPicture)(Buffer.from(bytes), owner, `ZIP ${name}`);
  }
  const sheets = await downloaded(() => invoke(commands.exportAllShotsPdf.en));
  await checkPdf(sheets.bytes, document.shots, sheets.name);
};

const editShots = async () => {
  await prepare();
  let document = await addShot(L.png_rectangle.en);
  const ids = value => value.shots.map(shot => shot.id);
  const settle = async (what, predicate) => (document = await waitDocument(what, predicate, 30_000));
  const reversible = async (what, act, done) => {
    const before = ids(await snapshot());
    await act();
    await settle(what, value => done(ids(value), before));
    const after = ids(document);
    await keys(`${mod}+z`);
    await settle(`undo of ${what}`, value => isDeepStrictEqual(ids(value), before));
    await keys(`${mod}+Shift+z`);
    await settle(`redo of ${what}`, value => isDeepStrictEqual(ids(value), after));
    journey.measures[what] = "undone and redone";
  };
  await openArtifact();
  const marked = async (row, expected, what) => journey.expect(await row.getByText(L.active_row.en, { exact: true }).first().waitFor({ state: expected ? "attached" : "detached", timeout: 5_000 }).then(() => true, () => false), `${what} is ${expected ? "not " : ""}marked "${L.active_row.en}"`);
  const readable = async (row, name) => {
    const width = await row.evaluate((node, label) => [...node.querySelectorAll("*")].find(part => !part.children.length && part.textContent === label)?.getBoundingClientRect().width ?? 0, name);
    journey.expect(width >= 20, `the row "${name}" shows ${Math.round(width)} px of its name`);
    for (const action of [L.delete_shot.en, L.delete_asset.en, L.select_shot.en, L.replace_model.en]) journey.expect(!await row.getByRole("button", { name: action, exact: true }).isVisible(), `the row "${name}" still carries the button "${action}"`);
  };
  for (const shot of document.shots) {
    await readable(shotRow(shot.id), shot.label);
    await marked(shotRow(shot.id), shot.id === document.activeShotId, `shot "${shot.label}"`);
  }
  for (const asset of document.assets) {
    await readable(assetRow(asset.id), asset.name);
    await marked(assetRow(asset.id), asset.id === document.activeAssetId, `asset "${asset.name}"`);
  }
  const first = document.shots[0], second = document.shots[1];
  await shotRow(first.id).click();
  journey.expect(await eventually(async () => (await preview().innerText()).includes(first.label)), `clicking the row of "${first.label}" does not show it in the preview`);
  await settle(`a click to activate "${first.label}"`, value => value.activeShotId === first.id);
  await marked(shotRow(first.id), true, `shot "${first.label}"`);
  const selected = count => eventually(async () => await page.getByText(`${L.selected_shots.en}: ${count}`, { exact: true }).count() > 0, 5_000);
  for (const modifier of [mod, "Shift"]) {
    await shotRow(first.id).click();
    await shotRow(second.id).click({ modifiers: [modifier] });
    journey.expect(await selected(2), `${modifier}+click does not add "${second.label}" to the selection`);
  }
  await shotRow(second.id).click({ modifiers: [mod] });
  journey.expect(await selected(1), `${mod}+click does not take "${second.label}" out of the selection`);
  await page.screenshot({ path: join(output, `${journey.id}-selected.png`) });
  const fromMenu = async (row, label) => {
    await row.click({ button: "right" });
    await page.getByRole("menuitem", { name: label }).first().click({ timeout: 10_000 });
  };
  await reversible("delete from the context menu", () => fromMenu(shotRow(second.id), L.delete_shot.en), (now, before) => now.length === before.length - 1);
  await openArtifact();
  await assetRow(document.assets[0].id).click({ button: "right" });
  for (const label of [L.replace_model.en, L.delete_asset.en]) journey.expect(await page.getByRole("menuitem", { name: label }).first().isVisible(), `the asset context menu lacks "${label}"`);
  await page.keyboard.press("Escape");
  const verb = async label => {
    await openArtifact();
    return treeRows(label, false);
  };
  await reversible("duplicate", async () => activate((await verb(L.duplicate_shots.en)).last()), (now, before) => now.length === before.length + 1);
  await reversible("delete", async () => activate((await verb(L.delete_shot.en)).last()), (now, before) => now.length === before.length - 1);
  const top = document.shots[0], last = document.shots.at(-1);
  await reversible("drag reorder", async () => {
    await openArtifact();
    const from = await shotRow(last.id).boundingBox(), to = await shotRow(top.id).boundingBox();
    await page.mouse.move(from.x + from.width - 11, from.y + from.height / 2);
    await page.mouse.down();
    await page.mouse.move(to.x + 60, to.y + 3, { steps: 20 });
    await page.screenshot({ path: join(output, `${journey.id}-dragging.png`) });
    await page.mouse.up();
  }, (now, before) => now.length === before.length && !isDeepStrictEqual(now, before));
};

const reload = async () => {
  await prepare();
  const big = await terrain();
  await redrawn("import 20 MB", () => chooseFile(big.file, () => keys(chord("importAssetRequest"))), 300_000);
  const before = await snapshot();
  await page.waitForTimeout(3_000);
  const started = performance.now();
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await skipTour();
  await inked(decoded(await drawing("the drawing after reload", 300_000)), "the drawing after reload");
  journey.measures.reloadToDrawingMs = Math.round(performance.now() - started);
  const palette = page.locator("[role='dialog'] [data-slot='command-input']").first();
  let presses = 0;
  for (; presses < 10 && !await palette.isVisible(); presses++) {
    await keys(`${mod}+p`);
    await palette.waitFor({ state: "visible", timeout: 3_000 }).catch(() => {});
  }
  journey.measures.paletteKeyPressesAfterReload = presses;
  journey.expect(presses === 1 && await palette.isVisible(), `after the reload the command palette opened after ${presses} presses of ${mod}+P`);
  await page.screenshot({ path: join(output, `${journey.id}-reloaded.png`) });
  await page.keyboard.press("Escape");
  await framed("the reopened document");
  const after = await snapshot();
  journey.expect(activeAsset(after)?.url === big.url, "the 20 MB model is not the active asset after the reload");
  for (const key of ["assets", "shots", "activeAssetId", "activeShotId"]) journey.expect(isDeepStrictEqual(after[key], before[key]), `${key} changed across the reload`);
  await redrawn("view after reload", async () => {
    await keys("1");
    await page.waitForTimeout(1_000);
    await keys(chord("useCurrentView"));
  }, 300_000);
};

const unnamedButtons = async what => {
  const nameless = page.getByRole("button", { name: /^\s*$/ });
  const unnamed = await nameless.count();
  if (!unnamed) return;
  const samples = await nameless.evaluateAll(all => all.slice(0, 8).map(node => node.outerHTML.slice(0, 160)));
  journey.expect(false, `${what}: ${unnamed} buttons without an accessible name ${samples.join(" ")}`);
};
const rowNamed = text => root.getByRole("treeitem", { name: text }).first();

const languagesAndAccess = async () => {
  for (const language of ["en", "de"]) {
    await boot({ locale: language === "de" ? "de-DE" : "en-US" });
    for (const [id, probe] of [["catalogue", rowNamed(L.model_asset[language])], ["inspection", root.getByRole("combobox", { name: L.drawing_projection[language], exact: true }).first()], ["artifact", page.getByText(L.shots[language], { exact: true }).first()]]) {
      if (!await probe.count()) await page.locator(`[id="framework.panel.${id}"]`).first().click();
      journey.expect(await probe.waitFor({ state: "attached", timeout: 20_000 }).then(() => true, () => false), `${language}: the ${id} panel lacks its ${language} label`);
      await unnamedButtons(`${language} ${id}`);
    }
    journey.expect((await page.locator("html").getAttribute("lang"))?.startsWith(language), `${language}: the page does not declare its language`);
    await page.getByText(language === "de" ? "Datei" : "File", { exact: true }).first().click();
    for (const id of ["importAssetRequest", "replaceAssetRequest"]) journey.expect(await page.getByText(commands[id][language], { exact: true }).first().waitFor({ timeout: 10_000 }).then(() => true, () => false), `${language}: the File menu lacks "${commands[id][language]}"`);
    journey.expect(!await page.getByText(language === "de" ? /Objekt-(Import|Ersetzungs)anfrage/ : /Asset Request/).count(), `${language}: the File menu shows internal command names`);
    await page.screenshot({ path: join(output, `8-${language}-menu.png`) });
    await page.keyboard.press("Escape");
    await page.screenshot({ path: join(output, `8-${language}.png`) });
  }

  await boot({ viewport: { width: 390, height: 844 }, touch: true });
  journey.expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "390 px: the page scrolls sideways");
  const surface = await page.locator("[data-surface-id]").first().boundingBox();
  journey.expect(surface && surface.width >= 300 && surface.height >= 200, `390 px: the first view is ${surface?.width}x${surface?.height}`);
  const outside = await page.getByRole("button").evaluateAll(all => all.filter(node => node.checkVisibility()).map(node => node.getBoundingClientRect()).filter(box => box.width && (box.right > innerWidth + 1 || box.left < -1)).length);
  journey.expect(!outside, `390 px: ${outside} visible buttons reach past the screen`);
  await page.getByRole("button", { name: "Panel", exact: true }).tap();
  const catalogue = page.locator('[id="framework.panel.catalogue"]').first();
  await catalogue.waitFor({ state: "attached", timeout: 20_000 });
  for (const id of ["artifact", "catalogue"]) {
    const tab = await page.locator(`[id="framework.panel.${id}"]`).first().boundingBox();
    journey.measures[`${id}TabLeftAt390`] = Math.round(tab?.x);
    journey.expect(tab && tab.x >= 0 && tab.x + tab.width <= 390, `390 px: the ${id} tab starts off screen at x=${Math.round(tab?.x)}`);
  }
  for (const [what, entry] of [["Chat", page.locator('[id="framework.chat"]')], ["sync status", page.locator('[id="s-sync-status"]')], ["presence", page.getByText(/No one else is here|local only/)]]) journey.expect(!await entry.first().isVisible(), `390 px: the ${what} entry is still shown`);
  await catalogue.tap();
  await unnamedButtons("390 px catalogue");
  await page.screenshot({ path: join(output, "8-mobile-catalogue.png") });
  await chooseFile(house.file, () => rowNamed(L.model_asset.en).tap());
  await says(L.model_kept_in_browser.en.replace("{name}", "🏠️house"), "390 px import");
  await page.screenshot({ path: join(output, "8-mobile-imported.png") });
  journey.expect(!await rowNamed(L.model_asset.en).isVisible(), "390 px: the full-screen panel stays open after the import");
  await page.getByRole("tab", { name: L.window_icon.en, exact: true }).tap();
  const image = preview().locator("img");
  await image.waitFor({ state: "visible", timeout: 90_000 });
  const shown = await image.boundingBox();
  journey.expect(shown.width >= 200 && shown.x >= -1 && shown.x + shown.width <= 391, `390 px: the drawing is ${Math.round(shown.width)} px wide at x=${Math.round(shown.x)}`);
  journey.expect(await image.evaluate(node => { const box = node.getBoundingClientRect(); return node.closest(".semio-icon-render-host").contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2)); }), "390 px: panels hide the drawing after import");
  await page.screenshot({ path: join(output, "8-mobile.png") });
  await page.getByRole("button", { name: "Menu", exact: true }).tap();
  await page.waitForTimeout(1_500);
  journey.measures.mobileMenu = (await page.getByRole("menuitem").allInnerTexts()).map(text => text.split("\n")[0]);
  await page.screenshot({ path: join(output, "8-mobile-menu.png") });
  const menu = page.getByRole("menuitem", { name: /^(File|Actions)/ }).first();
  if (await menu.count()) await menu.tap();
  await page.waitForTimeout(1_000);
  await page.screenshot({ path: join(output, "8-mobile-menu-file.png") });
  journey.expect(await page.getByText(commands.exportActiveShot.en).count(), "390 px: the menu offers no export of the drawing");
  journey.expect(!await page.getByText(/Hub and Spaces/).count(), "390 px: the menu offers hub entries");

  await boot();
  await drawing("the drawing before the first key");
  await chooseFile(house.file, () => page.keyboard.press(chord("importAssetRequest")));
  await page.waitForTimeout(3_000);
  const file = await downloaded(() => page.keyboard.press(chord("exportActiveShot")));
  journey.expect(file.bytes.length > 0, "keyboard: the export is empty");
  const focused = new Set();
  for (let step = 0; step < 40; step++) {
    await page.keyboard.press("Tab");
    focused.add(await page.evaluate(() => {
      const node = document.activeElement;
      return node === document.body ? "" : (node.getAttribute("aria-label") || node.textContent.trim() || node.getAttribute("title") || node.getAttribute("name") || node.tagName).slice(0, 60);
    }));
  }
  journey.expect(focused.size >= 10, `keyboard: Tab reaches only ${[...focused].join(", ")}`);
  journey.measures.tabOrder = [...focused];
};

const withoutJspi = async () => {
  for (const language of ["en", "de"]) {
    await open({ locale: language === "de" ? "de-DE" : "en-US", before: () => {
      delete WebAssembly.Suspending;
      delete WebAssembly.promising;
    } });
    await page.goto(origin, { waitUntil: "domcontentloaded" });
    const notice = page.locator('#semio-boot[role="alert"]');
    await notice.waitFor({ timeout: 30_000 });
    const texts = BOOT_PROGRESS_LANGUAGES[language], expected = texts.unsupported.replace("{title}", await page.title()).replace("{missing}", texts.requirements.jspi);
    const shown = await notice.innerText();
    journey.expect(shown.includes(expected), `${language}: the page says "${shown}", expected "${expected}"`);
    await page.waitForTimeout(3_000);
    journey.expect(await notice.isVisible() && await page.locator("html").getAttribute("data-semio-os-ready") === null, `${language}: the app started without JSPI`);
    await page.screenshot({ path: join(output, `9-${language}.png`) });
  }
};

/** 🔎️ Moves outwards from `centre` until the host names a transform handle of `kind` under the pointer. */
const handle = async (centre, kind) => {
  for (let radius = 0; radius <= 240; radius += 6) for (let angle = 0; angle < 360; angle += radius ? 10 : 360) {
    const point = { x: centre.x + radius * Math.cos(angle * Math.PI / 180), y: centre.y + radius * Math.sin(angle * Math.PI / 180) };
    await page.mouse.move(point.x, point.y);
    if ((await scene().getAttribute("data-gumball-handle-hit"))?.startsWith(kind)) return { ...point, angle: angle * Math.PI / 180 };
  }
  return null;
};
const handleOrigin = async () => (await sceneData("gumball-hits"))?.find(entry => entry.kind === "origin") ?? null;
const picked = async () => (await sceneData("selection-json"))?.selectedIds ?? [];
/** 🖱️ A point of the 3D view over the model: hovered points are tried outwards from its middle. */
const modelPoint = async id => {
  const box = await scene().locator("canvas").first().boundingBox();
  for (let radius = 0; radius <= 200; radius += 20) for (let angle = 0; angle < 360; angle += radius ? 30 : 360) {
    const point = { x: box.x + box.width / 2 + radius * Math.cos(angle * Math.PI / 180), y: box.y + box.height / 2 + radius * Math.sin(angle * Math.PI / 180) };
    await page.mouse.move(point.x, point.y);
    await page.waitForTimeout(80);
    if ((await sceneData("selection-json"))?.hoverTarget?.id === id) return point;
  }
  throw new Error("hovering never names the model");
};
const transform = async () => {
  await prepare();
  if (await page.getByRole("combobox", { name: L.drawing_projection.en, exact: true }).count()) await page.locator('[id="framework.panel.inspection"]').first().click();
  const id = (await snapshot()).activeAssetId;
  const assetOf = document => document.assets.find(asset => asset.id === id);
  const select = async () => {
    const point = await modelPoint(id);
    await page.mouse.click(point.x, point.y);
    journey.expect(await eventually(async () => isDeepStrictEqual(await picked(), [id])), `clicking the model selects ${(await picked()).join(", ") || "nothing"}`);
  };
  const utility = async name => {
    const control = () => page.getByRole("button", { name, exact: true }).or(page.getByRole("treeitem", { name, exact: true })).or(page.getByRole("radio", { name, exact: true })).or(page.getByRole("menuitem", { name, exact: true })).first();
    if (!await control().isVisible()) await page.locator('[id="framework.window.shootingScene.utilityBar.unfold"]').first().click();
    await control().click({ timeout: 10_000 });
  };
  /** 🧲️ Drags the handle of one transform, expects it in the document and in the 3D view, lets `seen` judge the drawing and takes it back with one undo. */
  const drag = async (name, kind, field, label, seen) => {
    if (!(await picked()).length) await select();
    await utility(name);
    journey.expect(await eventually(async () => await handleOrigin() !== null), `${label}: no transform handles appear`);
    const origin = await handleOrigin(), box = await scene().locator("canvas").first().boundingBox();
    if (!origin) return;
    const grip = await handle({ x: box.x + origin.sx, y: box.y + origin.sy }, kind);
    if (!grip) {
      journey.expect(false, `${label}: no handle of that kind lies within 240 px of the pivot`);
      return;
    }
    await page.screenshot({ path: join(output, `${journey.id}-${kind}.png`) });
    const before = assetOf(await snapshot());
    const heading = kind === "rotate" ? grip.angle + Math.PI / 2 : grip.angle;
    let after;
    await seen(label, async () => {
      await page.mouse.move(grip.x, grip.y);
      await page.mouse.down();
      await page.mouse.move(grip.x + 70 * Math.cos(heading), grip.y + 70 * Math.sin(heading), { steps: 14 });
      await page.mouse.up();
      after = assetOf(await waitDocument(`${label} to reach the document`, document => !isDeepStrictEqual(assetOf(document), before)));
    });
    journey.expect(!isDeepStrictEqual(after[field], before[field]), `${label} left ${field} at ${JSON.stringify(after[field])}`);
    const placed = async () => {
      const instance = (await sceneData("instances-json")).find(entry => entry.id === id);
      return isDeepStrictEqual([instance.position, instance.rotation, instance.scale], [after.origin, after.orientation ?? [0, 0, 0, 1], after.scale ?? [1, 1, 1]]);
    };
    journey.expect(await eventually(placed), `${label}: the 3D view does not follow the document`);
    await keys(`${mod}+z`);
    journey.expect(await waitDocument(`one undo to revert ${label}`, document => isDeepStrictEqual(assetOf(document), before), 20_000).then(() => true, () => false), `one undo does not revert the ${label} drag`);
  };
  /** 🎯️ A fitted shot is centred on its model, so a pure move leaves its drawing as it was. */
  const unchanged = async (label, act) => {
    const before = await drawing();
    await act();
    await page.waitForTimeout(3_000);
    journey.expect(await drawing() === before, `${label}: the drawing of a fitted shot changed with a move`);
  };
  await select();
  await drag("Move", "move", "origin", "move by its handle", unchanged);
  await drag("Rotate", "rotate", "orientation", "rotate by its handle", redrawn);
  await drag("Scale", "scale", "scale", "scale by its handle", redrawn);
  await orbit();
  await redrawn("fix the shot camera", () => keys(chord("useCurrentView")));
  await drag("Move", "move", "origin", "move under a fixed camera", redrawn);
  const gone = async how => journey.expect(await eventually(async () => !(await picked()).length && await handleOrigin() === null), `${how} leaves ${(await picked()).length} assets selected or the handles shown`);
  await select();
  const armed = async () => (await sceneData("selection-json"))?.activeUtility;
  if (await armed() === "move") {
    await utility("Move");
    journey.expect(await eventually(async () => await armed() !== "move" && await handleOrigin() === null), "clicking the active tool does not put it away");
  }
  await utility("Move");
  const panel = () => page.getByRole("button", { name: "Rotate", exact: true }).first().isVisible();
  journey.expect(await eventually(async () => await armed() === "move" && await handleOrigin() !== null), "choosing Move shows no handles");
  await page.keyboard.press("Escape");
  journey.expect(await eventually(async () => !await panel()), "the first Escape does not close the open tool panel");
  journey.expect(await armed() === "move" && isDeepStrictEqual(await picked(), [id]), "the first Escape does more than close the tool panel");
  await page.keyboard.press("Escape");
  journey.expect(await eventually(async () => await armed() !== "move" && await handleOrigin() === null), "the second Escape does not put the tool and its handles away");
  journey.expect(isDeepStrictEqual(await picked(), [id]), "the second Escape also drops the selection");
  await page.keyboard.press("Escape");
  await gone("the third Escape");
  await select();
  await page.waitForTimeout(250);
  const box = await scene().locator("canvas").first().boundingBox();
  await page.mouse.click(box.x + box.width * 0.25, box.y + box.height * 0.85);
  await gone("an empty click");
  for (const [what, chordKeys, change] of [["duplicate", chord("duplicateSelection"), 1], ["delete", chord("removeSelection"), -1]]) {
    await select();
    const count = (await snapshot()).assets.length;
    await page.keyboard.press(chordKeys);
    journey.expect(await waitDocument(`${what} of the selected asset`, document => document.assets.length === count + change, 20_000).then(() => true, () => false), `${chordKeys} does not ${what} the selected asset`);
    await keys(`${mod}+z`);
    await waitDocument(`undo of the ${what}`, document => document.assets.length === count, 20_000);
    await activateAsset({ id, name: "the model" });
  }
  journey.expect(!traffic.undeclared.length, `undeclared actions: ${traffic.undeclared.join(" | ")}`);
};

const duplicateInlineAssets = async () => {
  await boot();
  const forest = await readFile(join(workspace, "🧰️framework/🔨️modules/🖼️assets/🏚️abbau-aufbau/◀️hexagonal-cut-concrete-forest-left.glb"));
  const imported = [];
  for (const suffix of inlineDuplicate.names) {
    const name = `inline-duplicate-${suffix}`;
    const model = await write(`${name}.glb`, forest);
    await chooseFile(model.file, () => keys(chord("importAssetRequest")));
    const document = await waitDocument(`import ${name}`, doc => doc.assets.some(asset => asset.name === name));
    imported.push(document.assets.find(asset => asset.name === name));
  }
  assert(imported.every(asset => asset.url.startsWith("data:")), "The fixture must exercise inline models");
  const inlineBytes = imported.reduce((total, asset) => total + Buffer.byteLength(asset.url), 0);
  assert(inlineBytes > inlineDuplicate.minimumAggregateInlineBytesExclusive, `The selected inline models only contain ${inlineBytes} bytes`);
  journey.measures.selectedInlineBytes = inlineBytes;

  const before = await snapshot();
  const pickedIds = before.assets.map(asset => asset.id).sort();
  await scene().locator("canvas").first().click({ button: "middle" });
  await page.keyboard.press(`${mod}+a`);
  const selected = () => eventually(async () => isDeepStrictEqual((await picked()).sort(), pickedIds));
  assert(await selected(), `Select All did not select the scene assets: ${JSON.stringify(await picked())}`);

  const started = performance.now();
  await page.keyboard.press(chord("duplicateSelection"));
  const duplicated = await waitDocument("one duplicate of each selected asset", doc => doc.assets.length === before.assets.length + pickedIds.length, 45_000);
  journey.measures.duplicateMs = Math.round(performance.now() - started);
  const originalIds = new Set(before.assets.map(asset => asset.id));
  const copies = duplicated.assets.filter(asset => !originalIds.has(asset.id));
  assert.equal(new Set(copies.map(asset => asset.id)).size, pickedIds.length);
  assert.deepEqual(copies.map(asset => asset.url).sort(), before.assets.map(asset => asset.url).sort());
  const oracle = new Database(":memory:");
  try {
    oracle.run("CREATE TABLE original (url TEXT NOT NULL)");
    oracle.run("CREATE TABLE copy (url TEXT NOT NULL)");
    const addOriginal = oracle.query("INSERT INTO original VALUES (?)"), addCopy = oracle.query("INSERT INTO copy VALUES (?)");
    for (const asset of before.assets) addOriginal.run(asset.url);
    for (const asset of copies) addCopy.run(asset.url);
    const distinct = "SELECT url, count(*) AS n FROM original GROUP BY url EXCEPT SELECT url, count(*) AS n FROM copy GROUP BY url";
    const extra = "SELECT url, count(*) AS n FROM copy GROUP BY url EXCEPT SELECT url, count(*) AS n FROM original GROUP BY url";
    assert.deepEqual(oracle.query(distinct).all(), []);
    assert.deepEqual(oracle.query(extra).all(), []);
  } finally { oracle.close(); }
  assert.deepEqual(duplicated.assets.filter(asset => originalIds.has(asset.id)), before.assets);

  for (let step = 0; step < inlineDuplicate.undoSteps; step++) await keys(`${mod}+z`);
  await waitDocument("one undo restores every original asset", doc => isDeepStrictEqual(doc.assets, before.assets), 30_000);
  await keys(`${mod}+Shift+z`);
  await waitDocument("one redo restores every duplicate", doc => isDeepStrictEqual(doc.assets, duplicated.assets), 30_000);
  await page.locator('[data-semio-save-state="saved"]').waitFor({ timeout: 120_000 });
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await waitDocument("the complete duplication survives reload", doc => isDeepStrictEqual(doc.assets, duplicated.assets), 60_000);
};

const throttledReloads = async () => {
  await prepare();
  const before = await snapshot();
  await page.waitForTimeout(3_000);
  const processor = await context.newCDPSession(page);
  const failed = page.locator('[data-semio-document-opening="failed"]'), loading = page.locator('[data-semio-document-opening="loading"]');
  for (const [index, rate] of [4, 6, 8, 4, 6, 8, 4, 6].entries()) {
    await processor.send("Emulation.setCPUThrottlingRate", { rate });
    await page.setViewportSize(index % 2 ? { width: 1440, height: 900 } : { width: 375, height: 812 });
    const started = performance.now();
    await page.reload({ waitUntil: "domcontentloaded" });
    await ready();
    await waitUntil(`reload ${index + 1} to open the saved document`, async () => await failed.count() > 0 || !await loading.count(), 300_000, 500);
    journey.measures[`reload ${index + 1} at ${rate}x ms`] = Math.round(performance.now() - started);
    journey.expect(!await failed.count(), `reload ${index + 1} at ${rate}x CPU ended on the recovery screen`);
    if (await failed.count()) break;
  }
  await processor.send("Emulation.setCPUThrottlingRate", { rate: 1 });
  await page.setViewportSize({ width: 1600, height: 1000 });
  const after = await snapshot();
  for (const key of ["assets", "shots", "activeAssetId", "activeShotId"]) journey.expect(isDeepStrictEqual(after[key], before[key]), `${key} changed across the throttled reloads`);
};

/** 🖼️ Fails unless the outlines of the model, not the shot frame, span a good part of the 3D view around its middle without leaving it. */
const framesModel = async what => {
  let seen;
  const framed = await eventually(async () => {
    const canvas = scene().locator("canvas").first();
    await canvas.evaluate(node => node.setAttribute("data-framing-probe", ""));
    let screenshot;
    try { screenshot = await canvas.screenshot({ style: 'body * { visibility: hidden !important } canvas[data-framing-probe] { visibility: visible !important }' }); }
    finally { await canvas.evaluate(node => node.removeAttribute("data-framing-probe")); }
    const dimensions = await sharp(screenshot).metadata();
    const leftInset = Math.floor(dimensions.width * 0.1), topInset = Math.floor(dimensions.height * 0.1);
    const { data, info } = await sharp(screenshot).extract({ left: leftInset, top: topInset, width: dimensions.width - 2 * leftInset, height: dimensions.height - 2 * topInset }).greyscale().raw().toBuffer({ resolveWithObject: true });
    let left = info.width, top = info.height, right = 0, bottom = 0;
    for (let at = 0; at < data.length; at += info.channels) if (data[at] < 100) {
      const x = at / info.channels % info.width, y = Math.floor(at / info.channels / info.width);
      left = Math.min(left, x); right = Math.max(right, x); top = Math.min(top, y); bottom = Math.max(bottom, y);
    }
    seen = { span: Math.max((right - left) / info.width, (bottom - top) / info.height), x: (left + right) / 2 / info.width, y: (top + bottom) / 2 / info.height };
    return seen.span >= 0.35 && Math.abs(seen.x - 0.5) < 0.2 && Math.abs(seen.y - 0.5) < 0.2 && left > 0 && top > 0 && right < info.width - 1 && bottom < info.height - 1;
  });
  journey.expect(framed, `${what} does not frame the model: ${JSON.stringify(seen)}`);
};

const roleRoundTrip = async () => {
  await boot();
  const role = name => page.locator(`[id="playground.navbar.roles.${name}"]`).click();
  const paneOpen = async () => await page.locator('[id="framework.window.shootingScene.measures.fold"]').count() > 0;
  const rows = page.locator('[id="framework.panel.artifact"][aria-pressed="true"], [id="framework.panel.artifact"][aria-expanded="true"]');
  const noNotice = async what => journey.expect(!await page.getByText(/last change was not made|no other view to switch to/).count(), `${what} shows a notice`);
  const { shots, activeShotId } = await snapshot();
  await openArtifact();
  await page.locator('[id="framework.window.shootingScene.measures.unfold"]').click();
  await orbit();
  const left = await viewCamera();
  await role("editor");
  await page.waitForTimeout(1_500);
  await noNotice("choosing the active role");
  await role("viewer");
  await page.locator('[id="framework.window.shootingViewDrawing"]').waitFor({ timeout: 90_000 });
  await drawing("the viewer's drawing");
  const opened = await viewCamera();
  await framesModel("the viewer's 3D view");
  await inked(await scene().locator("canvas").first().screenshot(), "the viewer's 3D view");
  await page.screenshot({ path: join(output, `${journey.id}-viewer.png`) });
  await orbit();
  journey.expect(!sameCamera(opened, await viewCamera()), "the viewer's 3D view does not orbit");
  await page.locator('[id="framework.window.shootingViewDrawing.measures.unfold"]').click();
  const chooser = page.locator('[id="framework.window.shootingViewDrawing.measures"]');
  const group = chooser.getByRole("button", { name: L.shot.en, exact: true });
  if (await group.getAttribute("aria-expanded") !== "true") await group.click();
  for (const shot of shots) journey.expect(await chooser.getByRole("checkbox", { name: shot.label, exact: true }).waitFor({ timeout: 10_000 }).then(() => true, () => false), `the viewer offers no choice of the shot "${shot.label}"`);
  const other = shots.find(shot => shot.id !== activeShotId);
  await redrawn("the viewer's other shot", () => chooser.getByRole("checkbox", { name: other.label, exact: true }).click());
  journey.expect(await page.getByText(`${other.label} · `).first().isVisible(), `choosing "${other.label}" does not show its drawing`);
  await role("editor");
  await drawing("the editor's drawing after the round trip");
  journey.expect(await eventually(async () => sameCamera(left, await viewCamera())), `the editor's view was not kept: ${JSON.stringify(left)} became ${JSON.stringify(await viewCamera())}`);
  journey.expect(await eventually(async () => await rows.count() > 0), "the Artifact panel was closed by the round trip");
  journey.expect(await eventually(paneOpen), "the scene's window options were folded by the round trip");
  await page.waitForTimeout(3_000);
  await noNotice("the round trip");
};

/** 🔲️ A zoomed parallel view and a zoomed perspective view are drawn as their shot frame over the 3D view holds them. */
const currentViewFraming = async () => {
  await prepare();
  for (const [name, key] of [["parallel", views.find(view => view.view === "top").keys], ["perspective", views.find(view => view.view === "perspective").keys]]) {
    await keys(key);
    await page.waitForTimeout(1_500);
    const canvas = await scene().locator("canvas").first().boundingBox();
    await page.mouse.move(canvas.x + canvas.width / 2, canvas.y + canvas.height / 2);
    await page.mouse.wheel(0, -1_200);
    await page.waitForTimeout(1_500);
    const seen = await viewCamera(), box = await scene().boundingBox(), guide = await scene().locator("[data-icon-shot-frame]").first().boundingBox();
    await keys(chord("useCurrentView"));
    const document = await waitDocument(`the ${name} view to be taken over`, document => activeShot(document).autoFit === false, 60_000);
    const shot = activeShot(document), camera = document.savedCameras.find(entry => entry.id === shot.cameraId).camera;
    journey.expect(Math.abs(guide.width / guide.height - shot.width / shot.height) < 0.02, `${name}: the frame guide is ${Math.round(guide.width)}x${Math.round(guide.height)} for a sheet of ${shot.width}x${shot.height}`);
    const factor = name === "parallel" ? shot.width / Math.min(box.width, box.height * shot.width / shot.height) : box.height / Math.min(box.height, box.width * shot.height / shot.width);
    journey.expect(Math.abs(camera.zoom / (seen.zoom * factor) - 1) < 0.02, `${name}: the shot zoom is ${camera.zoom}, the frame shows ${seen.zoom * factor}`);
    await filled(decoded(await drawing()), `${name} zoomed view`);
    await page.screenshot({ path: join(output, `${journey.id}-${name}.png`) });
    await choose(L.shot_framing.en, L.shot_framing_fit.en);
  }
};

/** 💾️ The orbit and zoom left in the 3D view are the ones a reload shows. */
const reloadPose = async () => {
  await prepare();
  await orbit();
  const box = await scene().locator("canvas").first().boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.wheel(0, -300);
  await page.waitForTimeout(3_000);
  const left = await viewCamera();
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await skipTour();
  await drawing("the drawing after reload", 300_000);
  await page.waitForTimeout(5_000);
  const back = await viewCamera();
  for (const key of ["position", "target", "up", "zoom"]) journey.expect(isDeepStrictEqual(back[key], left[key]), `the reload changed the ${key} of the 3D view from ${JSON.stringify(left[key])} to ${JSON.stringify(back[key])}`);
};

/** 📐️ Sheet sizes, the dashed style, the DXF of the sheet and the zoom of the drawing preview. */
const sheetsAndDxf = async () => {
  await prepare();
  await openInspector();
  const paper = `A3 ${L.sheet_landscape.en}`;
  await redrawn("A3 landscape", () => choose(L.field_sheet_size.en, paper));
  let shot = activeShot(await snapshot());
  const millimetres = side => shot[side] / (shot.resolution ?? 96) * 25.4;
  journey.expect(Math.abs(millimetres("width") - 420) < 0.3 && Math.abs(millimetres("height") - 297) < 0.3, `${paper} is ${millimetres("width")}x${millimetres("height")} mm`);
  await redrawn("A3 at 150 dpi", () => type(L.field_resolution.en, 150));
  shot = activeShot(await snapshot());
  journey.expect(Math.abs(millimetres("width") - 420) < 0.2 && Math.abs(millimetres("height") - 297) < 0.2, `${paper} at 150 dpi is ${millimetres("width")}x${millimetres("height")} mm`);
  const dashed = decoded(await redrawn("dashed hidden lines", () => choose(L.style_preset.en, L.style_dashed_hidden.en))).toString("utf8");
  journey.expect(/stroke-dasharray/.test(dashed), "the dashed style draws no dashed line");
  const file = await downloaded(() => invoke(commands.exportActiveShotDxf.en)), text = file.bytes.toString("utf8");
  journey.measures["DXF ms"] = file.milliseconds;
  journey.measures["DXF bytes"] = file.bytes.length;
  journey.expect(file.name === `${shot.label}.dxf`, `the DXF is named ${file.name}`);
  const { default: Parser } = await import("dxf-parser").catch(() => ({}));
  if (Parser) journey.expect(new Parser().parseSync(text).entities.length > 10, "the DXF holds hardly any entity");
  else journey.notes.push("no DXF parser installed: only the structure was read");
  journey.expect(/^\s*0\r?\nSECTION/.test(text) && /\nEOF\s*$/.test(text), "the DXF is not framed by SECTION and EOF");
  const viewport = page.locator("[data-drawing-viewport]").first(), controls = page.locator("[data-drawing-controls]").first();
  const percent = async () => Number.parseInt(await controls.locator("output").textContent(), 10);
  const fitted = await percent();
  await controls.getByRole("button").nth(1).click();
  journey.expect(await eventually(async () => await percent() > fitted), `zooming in leaves the drawing at ${await percent()} %`);
  await viewport.hover();
  const before = await percent();
  await page.mouse.wheel(0, -300);
  journey.expect(await eventually(async () => await percent() > before), "the wheel does not zoom the drawing");
  await page.screenshot({ path: join(output, `${journey.id}-zoomed.png`) });
  await controls.getByRole("button", { name: "Fit", exact: false }).first().click();
  journey.expect(await eventually(async () => await percent() === fitted), `fitting ends at ${await percent()} %, it began at ${fitted} %`);
};

/** 🌲️ Every example of the list opens and is drawn, and the first one comes back, on a first and on a returning visit. */
const examples = async () => {
  await boot();
  await openExamples("first visit");
  await page.waitForTimeout(3_000);
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await openExamples("returning visit");
};
const openExamples = async visit => {
  await drawing("the first example's drawing");
  const list = page.getByRole("combobox", { name: "Example", exact: true });
  await list.click();
  const names = await page.getByRole("option").allInnerTexts();
  await page.keyboard.press("Escape");
  journey.expect(names.length > 1, `the list offers only ${names.join(", ")}`);
  for (const name of [...names.slice(1), names[0]]) {
    const before = await drawing(), started = performance.now();
    await list.click();
    await page.getByRole("option", { name, exact: true }).click();
    const cover = page.getByText("Reading your document", { exact: true });
    const image = await waitUntil(`the drawing of "${name}" on a ${visit}`, async () => { const now = await drawn(); return now && now !== before && !await cover.isVisible() ? now : null; }, 30_000, 50);
    journey.measures[`${visit}: ${name}`] = Math.round(performance.now() - started);
    await inked(decoded(image), `the drawing of "${name}"`);
    await page.waitForTimeout(1_500);
    await page.screenshot({ path: join(output, `16-${visit}-${name}.png`) });
  }
};

/** 📚️ A returning visitor starts a new document, finds the old one in the library with its picture and gets it back whole. */
const documentLibrary = async () => {
  await prepare();
  const kept = await snapshot();
  await page.waitForTimeout(4_000);
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await drawing("the drawing after the reload");
  const library = page.locator("[data-semio-document-library]"), rows = library.locator("[data-semio-document-id]");
  const openLibrary = async () => {
    await page.getByText("File", { exact: true }).first().click();
    await page.getByText("Documents in this browser…", { exact: true }).first().click();
    await library.waitFor({ timeout: 10_000 });
  };
  await openLibrary();
  await library.locator('[data-semio-action="create"]').click();
  await library.waitFor({ state: "detached", timeout: 20_000 });
  await waitDocument("a new document without the house", document => !document.assets.some(asset => asset.url === house.url));
  await drawing("the drawing of the new document");
  await page.waitForTimeout(4_000);
  await openLibrary();
  journey.expect(await rows.count() === 2, `the library lists ${await rows.count()} documents instead of 2`);
  const pictures = library.locator('[data-semio-document-thumbnail="image"]');
  journey.expect(await eventually(async () => await pictures.count() === 2, 10_000), `the library shows ${await pictures.count()} pictures for 2 documents`);
  await page.screenshot({ path: join(output, "17-library.png") });
  await rows.filter({ hasNotText: "Open now" }).first().getByRole("button").first().click();
  await library.waitFor({ state: "detached", timeout: 20_000 });
  const back = await waitDocument("the document with the house", document => activeModel(document, house));
  journey.expect(isDeepStrictEqual(back.shots, kept.shots), "the reopened document lost or changed shots");
  await drawing("the drawing of the reopened document");
};

/** 📱️ The folded Search control must not cover the drawing in either phone orientation. */
const mobileSearchClearance = async () => {
  for (const [name, viewport] of [["landscape", { width: 812, height: 375 }], ["portrait", { width: 390, height: 844 }]]) {
    await boot({ viewport, touch: true });
    await page.getByRole("tab", { name: L.window_icon.en, exact: true }).tap();
    const host = page.locator(".semio-icon-render-host:visible").first();
    const image = host.locator("img").first();
    await image.waitFor({ state: "visible", timeout: 90_000 });
    const window = host.locator('xpath=ancestor::*[@data-slot="window"][1]');
    const chip = window.locator('[data-slot="window-search-overlay"] [id$=".search.toggle"]');
    await chip.waitFor({ state: "visible", timeout: 20_000 });
    const [control, drawingBox] = await Promise.all([chip.boundingBox(), host.boundingBox()]);
    journey.measures[`${name} layout ancestry`] = await host.evaluate(node => { const rows = []; for (let e = node; e && rows.length < 9; e = e.parentElement) { const r = e.getBoundingClientRect(), c = getComputedStyle(e); rows.push({ slot: e.getAttribute("data-slot"), className: e.className, top: r.top, bottom: r.bottom, position: c.position, marginTop: c.marginTop }); } return rows; });
    assert.ok(control && drawingBox && control.width > 0 && control.height > 0 && drawingBox.width > 0 && drawingBox.height > 0, `${name}: missing Search or drawing bounds`);
    const overlap = Math.max(0, Math.min(control.x + control.width, drawingBox.x + drawingBox.width) - Math.max(control.x, drawingBox.x)) * Math.max(0, Math.min(control.y + control.height, drawingBox.y + drawingBox.height) - Math.max(control.y, drawingBox.y));
    journey.measures[`${name} Search overlap pixels`] = overlap;
    journey.expect(overlap <= 1, `${name}: Search overlaps the drawing by ${overlap} square pixels`);
    journey.expect(await image.evaluate(node => { const r = node.getBoundingClientRect(); return node.closest(".semio-icon-render-host").contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)); }), `${name}: the drawing center is covered`);
    await chip.tap();
    await window.locator('[data-slot="window-search-body"]').waitFor({ state: "visible", timeout: 10_000 });
    await chip.tap();
    await window.locator('[data-slot="window-search-body"]').waitFor({ state: "hidden", timeout: 10_000 });
    await page.screenshot({ path: join(output, `18-${name}.png`) });
  }
};

const all = [
  ["1", "cold load and warm reload", coldLoad],
  ["2", "example scene: 3D view and live drawing", exampleScene],
  ["3", "import GLB, glTF, OBJ, STL, PLY, 20 MB and a damaged file", imports],
  ["4", "every change redraws", changes],
  ["5", "export SVG, PNG, PDF, ZIP and copy", exportsAndCopy],
  ["6", "undo, redo, delete, duplicate, reorder", editShots],
  ["7", "reload keeps document and 20 MB model", reload],
  ["8", "German and English, 390 px touch, keyboard, accessible names", languagesAndAccess],
  ["9", "browser without JSPI", withoutJspi],
  ["10", "select and transform in the 3D view", transform],
  ["11", "editor to viewer and back: framed, drawing, view and layout kept", roleRoundTrip],
  ["12", "throttled reloads keep a saved document open", throttledReloads],
  ["13", "use current view takes the framing seen", currentViewFraming],
  ["14", "reload puts the 3D view back exactly", reloadPose],
  ["15", "paper sizes, dashed lines, DXF and preview zoom", sheetsAndDxf],
  ["16", "every example opens and is drawn", examples],
  ["17", "document library: new, listed with picture, reopened", documentLibrary],
  ["18", "phone Search clearance and interaction", mobileSearchClearance],
];
const diagnostic = ["inline-duplicate", "aggregate inline selection duplication and one-step undo", duplicateInlineAssets];
const selected = only ? [...all, diagnostic].filter(([id]) => only.split(",").includes(id)) : all;
assert.ok(selected.length, `no journey matches ${only}`);
const journeys = [];
try {
  for (const [id, title, run] of selected) {
    const problems = [], started = Date.now();
    journey = { id, title, measures: {}, notes: [], expect: (held, problem) => { if (!held) problems.push(problem); } };
    traffic = undefined;
    console.log(`journey ${id}: ${title}`);
    try {
      await run();
    } catch (error) {
      problems.push(String(error.message ?? error).split("\n").slice(0, 6).join(" | "));
    }
    problems.push(...(traffic?.errors ?? []).map(message => `page error: ${message}`));
    await page?.screenshot({ path: join(output, `${id}.png`), timeout: 15_000 }).catch(() => {});
    const report = { id, title, status: problems.length ? "fail" : "pass", problems, milliseconds: Date.now() - started, measures: journey.measures, notes: journey.notes, consoleErrors: traffic?.console ?? [], failedRequests: traffic?.failed ?? [], foreignRequests: traffic?.foreign ?? [] };
    journeys.push(report);
    console.log(`journey ${id}: ${report.status.toUpperCase()} ${problems.join("; ")}`);
    await writeFile(join(output, `report-${only ?? "all"}.json`), JSON.stringify({ origin, folder, journeys }, null, 2));
  }
} finally {
  await browser.close();
}
process.exitCode = journeys.every(entry => entry.status === "pass") ? 0 : 1;
