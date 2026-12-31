/** 🧰️ Journey steps for the tools around a run: presets, export files, mesh edits, display, cameras, alignment, region, faces,
 * inspection, viewer, German panels, retake advice, empty state, reload notice and accessibility. Every step opens its own
 * page; the ones that need a finished run take the document in `--shared <dir>` or reconstruct it themselves. Registered by `📜️journey.mjs`, which hands in its helpers.
 * A control that the page does not offer fails its step with `missing control: <name>`. */
import { saveCurrentBrowserDocumentV1, openBrowserDocumentFileV1, waitForBrowserDocumentSavedV1 } from "./📜️document-library-journey.mjs";
import { createRequire } from "node:module";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { inspectTexturedObj, verifyObjTexturePair } from "./📜️obj-texture-gate.mjs";
import { exportRowActionV1 } from "./📜️export-row-action.mjs";

/** 🔠️ The labels the steps read, per browser locale. */
const TEXTS = {
  "en-US": { media: "Import model", photos: "Import photos", video: "Import video", empty: "Nothing reconstructed yet", interrupted: "was interrupted", restart: "Start again", dismiss: "Dismiss", running: /(?:Running|Paused) · / },
  "de-DE": { media: "Modell importieren", photos: "Fotos importieren", video: "Video importieren", empty: "Noch nichts rekonstruiert", interrupted: "unterbrochen", restart: "Erneut starten", dismiss: "Ausblenden", running: /(?:Läuft|Pausiert) · / },
};

/** 📦️ The export rows of the Export tab with the file each one downloads. */
const FORMATS = [
  { id: "glb", file: "remodeling.glb" },
  { id: "obj", file: "remodeling-obj.zip" },
  { id: "stl", file: "remodeling.stl" },
  { id: "ply", file: "remodeling.ply" },
  { id: "ply-cloud", file: "remodeling-points.ply" },
  { id: "3mf", file: "remodeling.3mf" },
  { id: "las", file: "remodeling-points.las" },
];

/** 🧪️ Export rows with a unit, up axis and texture size that are not the format's own. */
const VARIANTS = [
  { kind: "stl", unit: "cm", up: "y", reference: "ply" },
  { kind: "obj", unit: "mm", up: "z", reference: "ply" },
  { kind: "ply", unit: "mm", up: "y", reference: "ply" },
  { kind: "3mf", unit: "cm", up: "y", reference: "ply" },
  { kind: "glb", unit: "mm", up: "z", reference: "ply" },
  { kind: "las", unit: "mm", up: "z", reference: "ply-cloud" },
];

/** 🔤️ Words that read the same in English and German. */
const SHARED_WORDS = new Set(["obj", "stl", "ply", "glb", "gltf", "las", "3mf", "zip", "dwg", "dxf", "json", "png", "jpeg", "mp4", "mov", "px", "sfm", "matching", "feature", "ingest", "dense", "mesh", "ransac", "voxel", "status", "stream", "streams", "frames", "genus", "structure", "from", "motion", "orb", "akaze", "harris", "huber", "cauchy", "start", "export", "material", "textur", "version", "parameter", "min", "max", "original"]);

/** 🧱️ A thin 4 × 4 slab, tilted, its centre at `centre`. */
function slab(centre = [0, 0, 0]) {
  const [a, b] = [(25 * Math.PI) / 180, (15 * Math.PI) / 180];
  const corner = index => {
    const [x, y, z] = [index & 1 ? 2 : -2, index & 2 ? 2 : -2, index & 4 ? 0.05 : -0.05];
    const [ty, tz] = [y * Math.cos(a) - z * Math.sin(a), y * Math.sin(a) + z * Math.cos(a)];
    return [x * Math.cos(b) + tz * Math.sin(b) + centre[0], ty + centre[1], -x * Math.sin(b) + tz * Math.cos(b) + centre[2]];
  };
  return { points: [0, 1, 2, 3, 4, 5, 6, 7].map(corner), faces: box().faces };
}

/** 🚚️ A mesh moved by `offset`. */
const moved = (mesh, offset) => ({ points: mesh.points.map(point => point.map((value, axis) => value + offset[axis])), faces: mesh.faces });

/** 📦️ The lowest and highest corner of flat xyz positions. */
function bounds(positions) {
  const low = [Infinity, Infinity, Infinity], high = [-Infinity, -Infinity, -Infinity];
  for (let at = 0; at < positions.length; at++) {
    low[at % 3] = Math.min(low[at % 3], positions[at]);
    high[at % 3] = Math.max(high[at % 3], positions[at]);
  }
  return { low, high };
}

/** ♿️ The axe rules that ask every control for a name. */
const NAME_RULES = ["button-name", "input-button-name", "label", "select-name", "link-name", "aria-command-name", "aria-input-field-name", "aria-toggle-field-name", "aria-tooltip-name", "aria-dialog-name", "aria-treeitem-name"];

/** 🌐️ An icosphere of radius 1 with `level` subdivisions, its radius jittered by `noise`. */
function sphere(level, noise = 0) {
  const t = (1 + Math.sqrt(5)) / 2;
  const points = [[-1, t, 0], [1, t, 0], [-1, -t, 0], [1, -t, 0], [0, -1, t], [0, 1, t], [0, -1, -t], [0, 1, -t], [t, 0, -1], [t, 0, 1], [-t, 0, -1], [-t, 0, 1]].map(point => point.map(value => value / Math.hypot(1, t)));
  let faces = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
  for (let turn = 0; turn < level; turn++) {
    const middles = new Map();
    const middle = (a, b) => {
      const key = a < b ? `${a}:${b}` : `${b}:${a}`;
      if (!middles.has(key)) {
        const sum = points[a].map((value, axis) => value + points[b][axis]);
        const length = Math.hypot(...sum);
        middles.set(key, points.push(sum.map(value => value / length)) - 1);
      }
      return middles.get(key);
    };
    faces = faces.flatMap(([a, b, c]) => {
      const [ab, bc, ca] = [middle(a, b), middle(b, c), middle(c, a)];
      return [[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]];
    });
  }
  let seed = 7;
  const next = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
  return { points: points.map(point => { const radius = 1 + (next() - 0.5) * noise; return point.map(value => value * radius); }), faces };
}

/** 🧩️ Several meshes as one. */
function merged(...parts) {
  const points = [], faces = [];
  for (const part of parts) {
    const base = points.length;
    points.push(...part.points);
    faces.push(...part.faces.map(face => face.map(index => index + base)));
  }
  return { points, faces };
}

/** 🔺️ A closed tetrahedron (4 triangles) away from the sphere. */
const tetrahedron = () => ({ points: [[3, 0, 0], [3.3, 0, 0], [3, 0.3, 0], [3, 0, 0.3]], faces: [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]] });

/** 🧊️ A closed box (12 triangles) away from the sphere. */
const box = () => ({
  points: [0, 1, 2, 3, 4, 5, 6, 7].map(corner => [-3 + (corner & 1) * 0.5, ((corner >> 1) & 1) * 0.5, ((corner >> 2) & 1) * 0.5]),
  faces: [[0, 2, 3], [0, 3, 1], [4, 5, 7], [4, 7, 6], [0, 1, 5], [0, 5, 4], [2, 6, 7], [2, 7, 3], [0, 4, 6], [0, 6, 2], [1, 3, 7], [1, 7, 5]],
});

/** 🕳️ A mesh without the triangles around its first vertex: one opening. */
const holed = mesh => ({ points: mesh.points, faces: mesh.faces.filter(face => !face.includes(0)) });

/** 📐️ Signed volume, radial spread and position signature of triangles. */
function measure(positions, indices) {
  let volume = 0;
  for (let at = 0; at < indices.length; at += 3) {
    const [a, b, c] = [0, 1, 2].map(corner => [0, 1, 2].map(axis => positions[indices[at + corner] * 3 + axis]));
    volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6;
  }
  const count = positions.length / 3;
  const centre = [0, 1, 2].map(axis => { let sum = 0; for (let at = axis; at < positions.length; at += 3) sum += positions[at]; return sum / count; });
  const radii = Array.from({ length: count }, (_, at) => Math.hypot(...centre.map((value, axis) => positions[at * 3 + axis] - value)));
  const mean = radii.reduce((sum, value) => sum + value, 0) / count;
  return { volume, spread: Math.sqrt(radii.reduce((sum, value) => sum + (value - mean) ** 2, 0) / count) / mean, signature: radii.reduce((sum, value) => sum + value * value, 0) };
}

/** 📏️ The sorted edge lengths of the bounding box of flat xyz positions. */
function extents(positions) {
  const { low, high } = bounds(positions);
  return high.map((value, axis) => value - low[axis]).sort((a, b) => a - b);
}

/** 🪜️ The tool steps, built on the helpers of the journey. */
export function toolSteps({ openSession, foldPanels, menu, download, results, reconstruct, modelPicture, changedShare, paint, orbitFrames, must, out, repo }) {
  const load = createRequire(join(repo, "package.json"));
  const library = name => import(pathToFileURL(load.resolve(name)).href);

  const fresh = async (state, options) => {
    await state.session?.close();
    state.session = undefined;
    return (state.session = await openSession(state.browser, options));
  };
  const at = (session, key) => session.page.locator(`[id$="/${key}"], [id="${key}"]`).first();
  const need = async (locator, name, timeout = 15000) => {
    const there = await locator.waitFor({ state: "visible", timeout }).then(() => true, () => false);
    must(there, `missing control: ${name}`);
    return locator;
  };
  const control = (session, key, timeout) => need(at(session, key), key, timeout);
  const press = async (session, key, label) => {
    const row = await control(session, key);
    await row.hover();
    await (await need(row.getByRole("button", { name: label, exact: true }).first(), `${key} › ${label}`)).click();
    await session.page.waitForTimeout(800);
  };
  const choose = async (session, key, option) => {
    await (await control(session, key)).click();
    await (await need(session.page.getByRole("option", { name: option, exact: true }).first(), `${key} option "${option}"`)).click();
    await session.page.waitForTimeout(800);
  };
  const field = async (session, key) => {
    const node = await control(session, key);
    return (await node.evaluate(element => element.tagName)) === "INPUT" ? node : node.locator("input").first();
  };
  const type = async (session, key, value) => {
    const input = await field(session, key);
    await input.fill(String(value));
    await input.press("Enter");
    await input.blur();
    await session.page.waitForTimeout(1500);
  };
  const undo = async session => {
    await menu(session, "edit", "undo");
    await session.idle({ quiet: 4, timeout: 180 });
  };
  const counts = async session => {
    const text = await results(session);
    const found = /([\d.,']+) vertices?, ([\d.,']+) (?:triangles|Dreiecke)/i.exec(text);
    must(found, `no mesh counts in Results: ${text.slice(0, 300)}`);
    const whole = value => Number(value.replace(/\D/g, ""));
    const cloud = name => Number(new RegExp(`${name}[^:]*: (\\d+)`, "i").exec(text)?.[1] ?? 0);
    return { vertices: whole(found[1]), triangles: whole(found[2]), sparse: cloud("Sparse point cloud"), dense: cloud("Dense point cloud") };
  };

  const importMesh = async (state, name, mesh) => {
    const session = await fresh(state);
    const path = join(out, `${name}.obj`);
    writeFileSync(path, [...mesh.points.map(point => `v ${point.join(" ")}`), ...mesh.faces.map(face => `f ${face.map(index => index + 1).join(" ")}`), ""].join("\n"));
    await session.show("remodeling.media");
    await need(at(session, "remodeling-media.import-model"), "remodeling-media.import-model (Import model)");
    await session.importFiles(TEXTS["en-US"].media, [path]);
    await session.page.waitForTimeout(3000);
    await session.idle({ quiet: 5, timeout: 600 });
    const started = Date.now();
    for (;;) {
      if (/([\d.,']+) vertices?, ([\d.,']+) (?:triangles|Dreiecke)/i.test(await results(session))) break;
      const notices = await session.page.locator('[role="status"], [role="alert"]').allInnerTexts();
      const said = notices.find(text => text.includes(name));
      must(said === undefined, `the import of ${name}.obj answered: ${said?.slice(0, 300)}`);
      must(Date.now() - started < 180000, `the import of ${name}.obj shows neither a mesh nor a notice after 180 s`);
      await session.page.waitForTimeout(2000);
    }
    console.log(`${name}.obj imported ${Math.round((Date.now() - started) / 1000)} s after the page went idle`);
    const imported = await counts(session);
    must(imported.triangles === mesh.faces.length, `the imported mesh has ${imported.triangles} triangles, the file ${mesh.faces.length}`);
    return session;
  };

  const sharedAt = process.argv.indexOf("--shared");
  const shared = sharedAt < 0 ? undefined : process.argv[sharedAt + 1];
  const makeRun = async state => {
    const session = await fresh(state, { example: "synthetic-orbit" });
    await reconstruct(session);
    await dismissRun(session);
    const found = await counts(session);
    await waitForBrowserDocumentSavedV1(session);
    const path = await saveCurrentBrowserDocumentV1(session, join(out, "tool-reconstruction.semio-document"), 180000);
    state.toolsDocument = path;
    if (shared) {
      state.toolsDocument = join(shared, "tools-document.semio-document");
      writeFileSync(state.toolsDocument, readFileSync(path));
    }
    return { ...found, document: state.toolsDocument };
  };
  const openRun = async (state, options) => {
    const kept = shared && readdirSync(shared).find(name => name === "tools-document.semio-document");
    if (!state.toolsDocument && kept) state.toolsDocument = join(shared, kept);
    if (!state.toolsDocument) await makeRun(state);
    const session = await fresh(state, options);
    await openBrowserDocumentFileV1(session, state.toolsDocument, 600000);
    await session.idle({ quiet: 8, timeout: 600 });
    return session;
  };

  const geometry = async session => {
    const { NodeIO } = await library("@gltf-transform/core");
    const bytes = await saveExport(session, FORMATS[0]);
    const document = await new NodeIO().readBinary(new Uint8Array(bytes));
    const positions = [], indices = [];
    for (const primitive of document.getRoot().listMeshes().flatMap(mesh => mesh.listPrimitives())) {
      const base = positions.length / 3;
      for (const value of primitive.getAttribute("POSITION").getArray()) positions.push(value);
      for (const value of primitive.getIndices().getArray()) indices.push(value + base);
    }
    must(indices.length > 0, "the exported GLB has no triangles");
    return measure(positions, indices);
  };

  const dismissRun = async session => {
    await session.show("remodeling.run");
    const dismiss = session.page.locator('[id^="panel:remodeling.run/"][id$=".toolRunDismiss"]').first();
    if (!(await dismiss.waitFor({ state: "visible", timeout: 5000 }).then(() => true, () => false))) return;
    const started = Date.now();
    let clicked = false;
    while (await dismiss.isVisible()) {
      must(Date.now() - started < 300000, "the run is still not dismissed after 300 s");
      if (!clicked && (await dismiss.isEnabled({ timeout: 500 }).catch(() => false))) clicked = await dismiss.click({ timeout: 2000 }).then(() => true, () => false);
      await session.page.waitForTimeout(1000);
      if (clicked && (await dismiss.isEnabled({ timeout: 500 }).catch(() => false)) && (await dismiss.getAttribute("aria-busy", { timeout: 500 }).catch(() => null)) !== "true") clicked = false;
    }
    console.log(`dismissed the run after ${Math.round((Date.now() - started) / 1000)} s`);
    await session.idle({ quiet: 3, timeout: 120 });
  };

  const finishEdit = async session => {
    await session.show("remodeling.run");
    const button = await need(session.page.getByRole("button", { name: "Finalize", exact: true }).first(), "toolRunFinalize after the mesh edit", 300000);
    const deadline = Date.now() + 300000;
    while (!(await button.isEnabled()) && Date.now() < deadline) await session.page.waitForTimeout(500);
    must(await button.isEnabled(), "Finalize of the mesh edit stays disabled");
    await button.click();
    await session.idle({ quiet: 5, timeout: 600 });
    await dismissRun(session);
  };

  const startEdit = async session => {
    await foldPanels(session);
    await (await need(session.page.locator('[id="framework.category.tool"]').first(), "framework.category.tool")).click();
    await session.page.waitForTimeout(800);
    const tool = await need(session.page.locator('[id="tool.meshEdit"]').first(), "tool.meshEdit (Mesh editing)");
    if ((await tool.getAttribute("aria-selected")) !== "true" && (await tool.getAttribute("aria-pressed")) !== "true") await tool.click();
    await session.page.waitForTimeout(800);
    await session.show("remodeling.run");
    await (await need(session.page.locator('[id$="framework.toolRun.ready.toolRunStart"]').first(), "toolRunStart of Mesh editing", 60000)).click();
  };

  const meshEdit = async (session, operation, settings = {}) => {
    await session.show("remodeling.mesh");
    await choose(session, "remodeling-mesh.operation.control", operation);
    for (const [name, value] of Object.entries(settings)) await type(session, `remodeling-mesh.${name}.control`, value);
    await startEdit(session);
    await finishEdit(session);
  };

  const editStep = (id, title, mesh, operation, settings, check) => ({
    id,
    title,
    async run(state) {
      const session = await importMesh(state, id, mesh());
      const before = { ...(await counts(session)), ...(await geometry(session)) };
      await meshEdit(session, operation, settings);
      const after = { ...(await counts(session)), ...(await geometry(session)) };
      check(before, after);
      await undo(session);
      const undone = { ...(await counts(session)), ...(await geometry(session)) };
      must(undone.triangles === before.triangles && undone.vertices === before.vertices, `Undo left ${undone.vertices} vertices and ${undone.triangles} triangles instead of ${before.vertices} and ${before.triangles}`);
      must(Math.abs(undone.signature - before.signature) <= before.signature * 1e-6 && Math.sign(undone.volume) === Math.sign(before.volume), "Undo did not restore the geometry");
      return { before, after };
    },
  });

  const saveExport = async (session, format) => {
    await session.show("remodeling.export");
    const pending = session.page.waitForEvent("download", { timeout: 300000 });
    pending.catch(() => {});
    await press(session, `remodeling-export.${format.id}`, "Export");
    const got = await pending;
    must(got.suggestedFilename() === format.file, `${format.id} downloads ${got.suggestedFilename()}, not ${format.file}`);
    const path = join(out, format.file);
    await got.saveAs(path);
    return readFileSync(path);
  };

  const parsers = {
    async glb(bytes, expected) {
      const report = await load("gltf-validator").validateBytes(new Uint8Array(bytes));
      must(report.issues.numErrors === 0, `glTF validator: ${JSON.stringify(report.issues.messages.filter(row => row.severity === 0).slice(0, 3))}`);
      must(report.info.totalTriangleCount === expected.triangles, `GLB holds ${report.info.totalTriangleCount} triangles, Results ${expected.triangles}`);
      must(report.info.hasTextures, "GLB holds no texture");
      return { triangles: report.info.totalTriangleCount };
    },
    async obj(bytes, expected) {
      const { unzipSync, strFromU8 } = load("fflate");
      const { OBJLoader } = await library("three/examples/jsm/loaders/OBJLoader.js");
      const entries = unzipSync(new Uint8Array(bytes));
      const named = ending => Object.keys(entries).find(name => name.toLowerCase().endsWith(ending));
      const [obj, mtl] = [named(".obj"), named(".mtl")];
      must(obj && mtl, `zip holds ${Object.keys(entries).join(", ")}`);
      const texture = /^map_Kd (.+)$/m.exec(strFromU8(entries[mtl]))?.[1].trim();
      must(texture && entries[texture]?.length > 100, `the material names the texture ${texture}, the zip holds ${Object.keys(entries).join(", ")}`);
      const meshes = [];
      new OBJLoader().parse(strFromU8(entries[obj])).traverse(child => child.isMesh && meshes.push(child));
      const triangles = meshes.reduce((sum, mesh) => sum + mesh.geometry.getAttribute("position").count / 3, 0);
      must(triangles === expected.triangles, `OBJ holds ${triangles} triangles, Results ${expected.triangles}`);
      return { triangles, entries: Object.keys(entries) };
    },
    async stl(bytes, expected) {
      const { STLLoader } = await library("three/examples/jsm/loaders/STLLoader.js");
      must(bytes.length === 84 + 50 * bytes.readUInt32LE(80), `STL length ${bytes.length} does not fit ${bytes.readUInt32LE(80)} triangles`);
      const geometry = new STLLoader().parse(new Uint8Array(bytes).buffer);
      const triangles = geometry.getAttribute("position").count / 3;
      must(triangles === expected.triangles, `STL holds ${triangles} triangles, Results ${expected.triangles}`);
      return { triangles, extents: extents(geometry.getAttribute("position").array) };
    },
    async ply(bytes, expected) {
      const { PLYLoader } = await library("three/examples/jsm/loaders/PLYLoader.js");
      const geometry = new PLYLoader().parse(new Uint8Array(bytes).buffer);
      const header = bytes.subarray(0, bytes.indexOf("end_header")).toString("latin1");
      const vertices = Number(/element vertex (\d+)/.exec(header)?.[1]), faces = Number(/element face (\d+)/.exec(header)?.[1]);
      must(faces === expected.triangles, `PLY declares ${faces} faces, Results ${expected.triangles}`);
      const triangles = (geometry.index ? geometry.index.count : geometry.getAttribute("position").count) / 3;
      must(triangles === faces && vertices > 0, `PLY loader reads ${triangles} of ${faces} faces`);
      return { vertices, triangles, extents: extents(geometry.getAttribute("position").array) };
    },
    async "ply-cloud"(bytes, expected) {
      const { PLYLoader } = await library("three/examples/jsm/loaders/PLYLoader.js");
      const geometry = new PLYLoader().parse(new Uint8Array(bytes).buffer);
      const points = geometry.getAttribute("position").count;
      must(points > 0 && [expected.sparse, expected.dense].includes(points), `PLY cloud holds ${points} points, Results sparse ${expected.sparse} dense ${expected.dense}`);
      must(geometry.getAttribute("color")?.count === points, "PLY cloud has no colour per point");
      return { points };
    },
    async "3mf"(bytes, expected) {
      const { unzipSync, strFromU8 } = load("fflate");
      const entries = unzipSync(new Uint8Array(bytes));
      for (const name of ["[Content_Types].xml", "_rels/.rels", "3D/3dmodel.model"]) must(entries[name], `3MF misses ${name}`);
      const xml = strFromU8(entries["3D/3dmodel.model"]);
      must(/<model[^>]*unit="millimeter"/.test(xml) && /<\/model>\s*$/.test(xml), "3MF model is not a complete millimetre model");
      const vertices = xml.match(/<vertex /g)?.length ?? 0;
      const triangles = [...xml.matchAll(/<triangle v1="(\d+)" v2="(\d+)" v3="(\d+)"/g)];
      must(triangles.length === expected.triangles, `3MF holds ${triangles.length} triangles, Results ${expected.triangles}`);
      must(triangles.every(match => match.slice(1).every(index => Number(index) < vertices)), "3MF triangle refers to a missing vertex");
      return { vertices, triangles: triangles.length };
    },
    async las(bytes, expected) {
      must(bytes.subarray(0, 4).toString("latin1") === "LASF", "no LASF signature");
      must(bytes[24] === 1 && bytes[25] === 2, `LAS version ${bytes[24]}.${bytes[25]}`);
      const [header, offset, record, points] = [bytes.readUInt16LE(94), bytes.readUInt32LE(96), bytes.readUInt16LE(105), bytes.readUInt32LE(107)];
      must(header === 227 && offset >= header && bytes[104] === 2 && record === 26, `LAS header ${header}, data at ${offset}, format ${bytes[104]}, record ${record}`);
      must(bytes.length === offset + record * points, `LAS length ${bytes.length} does not fit ${points} points`);
      must([expected.sparse, expected.dense].includes(points), `LAS holds ${points} points, Results sparse ${expected.sparse} dense ${expected.dense}`);
      for (let axis = 0; axis < 3; axis++) {
        const [scale, shift] = [bytes.readDoubleLE(131 + axis * 8), bytes.readDoubleLE(155 + axis * 8)];
        const [high, low] = [bytes.readDoubleLE(179 + axis * 16), bytes.readDoubleLE(187 + axis * 16)];
        let minimum = Infinity, maximum = -Infinity;
        for (let point = 0; point < points; point++) {
          const value = bytes.readInt32LE(offset + point * record + axis * 4) * scale + shift;
          minimum = Math.min(minimum, value);
          maximum = Math.max(maximum, value);
        }
        must(Math.abs(minimum - low) <= scale && Math.abs(maximum - high) <= scale, `LAS bounds of axis ${axis} are ${low}…${high}, the points span ${minimum}…${maximum}`);
      }
      return { points };
    },
  };

  const canvasBox = async session => {
    const boxes = await session.page.locator("canvas").evaluateAll(all => all.map(canvas => { const box = canvas.getBoundingClientRect(); return { x: box.x, y: box.y, width: box.width, height: box.height }; }));
    must(boxes.length > 0, "missing control: Model window canvas");
    return boxes.sort((a, b) => b.width * b.height - a.width * a.height)[0];
  };
  const measureControl = async (session, id, window = "remodeling-main", segment = "remodelingMain") => {
    const node = session.page.locator(`[id="${window}/${id}"]`).first();
    if (!(await node.isVisible().catch(() => false))) await session.page.locator(`[id="framework.window.${segment}.measures.unfold"]`).first().click({ timeout: 8000 }).catch(() => {});
    return need(node, `${window}/${id}`);
  };
  const setLayer = async (session, layer, on) => {
    const toggle = await measureControl(session, `remodeling-measure-layer-${layer}`);
    if (((await toggle.getAttribute("aria-pressed")) === "true") !== on) {
      await toggle.click();
      await session.idle({ quiet: 4, timeout: 120 });
    }
    must(((await toggle.getAttribute("aria-pressed")) === "true") === on, `the ${layer} layer does not turn ${on ? "on" : "off"}`);
  };
  const openWindow = async (session, id) => {
    await foldPanels(session);
    if (await session.page.locator(`[id*="${id}."]`).first().isVisible().catch(() => false)) return;
    await session.panel("ui.menuBar.window").click();
    await (await need(session.page.locator(`[id="window.${id}"]`).first(), `window.${id}`)).click();
    await session.idle({ quiet: 4, timeout: 180 });
  };

  const armUtility = async (session, id, name) => {
    await foldPanels(session);
    const utility = session.page.locator(`[id="${id}"], [id$="/${id}"]`).or(session.page.getByRole("button", { name, exact: true })).first();
    if (!(await utility.isVisible().catch(() => false))) await session.page.locator('[id$=".group.selection"], [id="selection"]').first().click({ timeout: 8000 }).catch(() => {});
    await (await need(utility, `utility ${id} (${name})`)).click();
    await session.page.waitForTimeout(1500);
  };
  const stroke = async (session, shifts) => {
    const canvas = await canvasBox(session);
    const points = shifts.map(([x, y]) => [canvas.x + canvas.width * (0.5 + x), canvas.y + canvas.height * (0.5 + y)]);
    await session.page.mouse.move(...points[0]);
    await session.page.mouse.down();
    for (const point of points.slice(1)) await session.page.mouse.move(...point, { steps: 8 });
    await session.page.mouse.up();
    await session.page.waitForTimeout(3000);
  };
  const clickAt = async (session, x, y) => {
    const canvas = await canvasBox(session);
    await session.page.mouse.click(canvas.x + canvas.width * (0.5 + x), canvas.y + canvas.height * (0.5 + y));
    await session.page.waitForTimeout(2000);
  };
  const faceNote = async session => (await control(session, "remodeling-model.faces")).innerText();
  const selectedFaces = async session => Number(/^(\d+) faces selected/.exec(await faceNote(session))?.[1] ?? 0);
  const faceKey = async (session, key) => {
    await session.page.keyboard.press(key);
    await session.page.waitForTimeout(3000);
  };
  const values = async (session, prefix, names) => {
    const read = [];
    for (const name of names) read.push(await (await field(session, `${prefix}.${name}.control`)).inputValue());
    return read;
  };
  const PLACEMENT = ["scale", "x", "y", "z", "rx", "ry", "rz"];
  const REGION = ["cx", "cy", "cz", "wx", "wy", "wz", "rx", "ry", "rz"];
  const expand = async (session, key) => {
    const group = await control(session, key);
    const closed = session.page.locator(`[id$="/${key}"][aria-expanded="false"], [id$="/${key}"] [aria-expanded="false"]`).first();
    if (await closed.count()) await closed.click();
    else await group.click();
    await session.page.waitForTimeout(600);
  };

  const variantFile = async (session, kind, unit, up, texture) => {
    await session.show("remodeling.export");
    const id = `remodeling-export.${kind}`;
    const rowKey = `${id}.${texture ? `${texture}.` : ""}${unit}.${up}`;
    if (!(await at(session, rowKey).isVisible().catch(() => false))) await expand(session, `${id}.${texture ?? "others"}`);
    const pending = session.page.waitForEvent("download", { timeout: 300000 });
    pending.catch(() => {});
    await press(session, rowKey, "Export");
    const got = await pending;
    const path = join(out, `${kind}-${unit}-${up}-${texture ?? "original"}-${got.suggestedFilename()}`);
    await got.saveAs(path);
    return readFileSync(path);
  };

  const positionsOf = async (kind, bytes) => {
    const buffer = () => new Uint8Array(bytes).buffer;
    if (kind === "stl") return Array.from(new (await library("three/examples/jsm/loaders/STLLoader.js")).STLLoader().parse(buffer()).getAttribute("position").array);
    if (kind.startsWith("ply")) return Array.from(new (await library("three/examples/jsm/loaders/PLYLoader.js")).PLYLoader().parse(buffer()).getAttribute("position").array);
    const { unzipSync, strFromU8 } = load("fflate");
    const positions = [];
    if (kind === "obj") {
      const entries = unzipSync(new Uint8Array(bytes));
      const { OBJLoader } = await library("three/examples/jsm/loaders/OBJLoader.js");
      new OBJLoader().parse(strFromU8(entries[Object.keys(entries).find(name => name.endsWith(".obj"))])).traverse(child => {
        if (child.isMesh) for (const value of child.geometry.getAttribute("position").array) positions.push(value);
      });
    } else if (kind === "3mf") {
      for (const match of strFromU8(unzipSync(new Uint8Array(bytes))["3D/3dmodel.model"]).matchAll(/<vertex x="([^"]+)" y="([^"]+)" z="([^"]+)"/g)) positions.push(Number(match[1]), Number(match[2]), Number(match[3]));
    } else if (kind === "glb") {
      const { NodeIO } = await library("@gltf-transform/core");
      const document = await new NodeIO().readBinary(new Uint8Array(bytes));
      for (const primitive of document.getRoot().listMeshes().flatMap(mesh => mesh.listPrimitives())) for (const value of primitive.getAttribute("POSITION").getArray()) positions.push(value);
    } else {
      const [offset, record, points] = [bytes.readUInt32LE(96), bytes.readUInt16LE(105), bytes.readUInt32LE(107)];
      for (let point = 0; point < points; point++) for (let axis = 0; axis < 3; axis++) positions.push(bytes.readInt32LE(offset + point * record + axis * 4) * bytes.readDoubleLE(131 + axis * 8) + bytes.readDoubleLE(155 + axis * 8));
    }
    must(positions.length > 0, `${kind} holds no positions`);
    return positions;
  };

  const textureEdge = async (kind, bytes) => {
    let image;
    if (kind === "obj") {
      const entries = load("fflate").unzipSync(new Uint8Array(bytes));
      image = entries[Object.keys(entries).find(name => /\.(png|jpe?g)$/i.test(name))];
    } else {
      const { NodeIO } = await library("@gltf-transform/core");
      image = (await new NodeIO().readBinary(new Uint8Array(bytes))).getRoot().listTextures()[0]?.getImage();
    }
    must(image, `${kind} holds no texture image`);
    const { width, height } = await load("sharp")(Buffer.from(image)).metadata();
    return Math.max(width, height);
  };

  const panelWords = async (session, id) => {
    await session.show(id);
    const inside = session.page.locator(`[id^="panel:${id}/"]`);
    await need(inside.first(), `contents of panel ${id}`);
    for (let turn = 0; turn < 40; turn++) {
      const closed = session.page.locator(`[id^="panel:${id}/"][aria-expanded="false"]:not([role="combobox"]), [id^="panel:${id}/"] [aria-expanded="false"]:not([role="combobox"])`).first();
      if (!(await closed.isVisible().catch(() => false))) break;
      await closed.click();
      await session.page.waitForTimeout(300);
    }
    const read = await inside.evaluateAll(nodes => {
      const texts = new Set(), clipped = new Set();
      for (const node of nodes)
        for (const element of [node, ...node.querySelectorAll("*")]) {
          const own = [...element.childNodes].filter(child => child.nodeType === 3).map(child => child.textContent).join("").trim();
          if (!own || element.getBoundingClientRect().width <= 1) continue;
          texts.add(own);
          for (let box = element; box && box !== node.parentElement; box = box.parentElement) {
            const style = getComputedStyle(box);
            const wide = style.overflowX !== "visible" && box.scrollWidth > box.clientWidth + 1 && !/auto|scroll/.test(style.overflowX);
            const tall = style.overflowY !== "visible" && box.scrollHeight > box.clientHeight + 1 && !/auto|scroll/.test(style.overflowY);
            if (wide || tall) {
              clipped.add(own);
              break;
            }
          }
        }
      return { texts: [...texts], clipped: [...clipped] };
    });
    const tab = (await session.panel(id).first().innerText()).trim();
    if (tab) read.texts.push(tab);
    return read;
  };

  const axeSource = () => readFileSync(load.resolve("axe-core/axe.min.js"), "utf8");
  const unnamed = async (session, where) => {
    if (!(await session.page.evaluate(() => Boolean(window.axe)))) await session.page.evaluate(axeSource());
    const found = await session.page.evaluate(async rules => (await window.axe.run(document, { runOnly: { type: "rule", values: rules }, resultTypes: ["violations"] })).violations.flatMap(violation => violation.nodes.map(node => `${violation.id} ${node.target.join(" ")}`)), NAME_RULES);
    return found.map(row => `${where}: ${row}`);
  };
  const keyboardReach = async (page, ending, name) => {
    const here = () => page.evaluate(ending => {
      for (let node = document.activeElement; node && node !== document.body; node = node.parentElement) if (node.id === ending || node.id.endsWith(`/${ending}`) || node.id.endsWith(`.${ending}`)) return true;
      return false;
    }, ending);
    const explored = new Set();
    for (let stop = 0; stop < 200; stop++) {
      await page.keyboard.press("Tab");
      if (await here()) return;
      const group = await page.evaluate(() => {
        const owner = document.activeElement?.closest('[role="tree"]');
        return owner ? (owner.id || `${owner.getAttribute("role")}:${[...document.querySelectorAll(`[role="${owner.getAttribute("role")}"]`)].indexOf(owner)}`) : null;
      });
      if (!group || explored.has(group)) continue;
      explored.add(group);
      for (let move = 0; move < 30; move++) {
        await page.keyboard.press("ArrowDown");
        if (await here()) return;
      }
    }
    must(false, `the keyboard does not reach ${name}`);
  };

  return [
    {
      id: "tool-export-finished-obj-1024",
      title: "the finished sample exports OBJ with its 2048 texture resized to 1024 and its geometry intact",
      async run(state) {
        const session = await fresh(state);
        await session.page.getByText("Look at a finished model", { exact: true }).click({ timeout: 90000 });
        await session.idle({ quiet: 5, timeout: 180 });
        const expected = await counts(session);
        const original = await inspectTexturedObj(await saveExport(session, FORMATS.find(format => format.id === "obj")));
        const resized = await inspectTexturedObj(await variantFile(session, "obj", "m", "y", "1024"));
        return verifyObjTexturePair(original, resized, expected.triangles);
      },
    },
    {
      id: "tools-run",
      title: "synthetic-orbit reconstructed once; its document is the start of the tool steps",
      run: makeRun,
    },
    {
      id: "tool-presets",
      title: "quality presets set their values, say what they are for, and every setting is explained",
      async run(state) {
        const session = await fresh(state);
        await session.show("remodeling.parameters");
        const seen = [];
        for (const [preset, help, frames] of [["Fast preview", "A rough result", "80"], ["Detailed", "The finest surface", "300"], ["Balanced", "Good detail in moderate time", "200"]]) {
          await choose(session, "remodeling-parameters.preset.control", preset);
          must((await session.text()).includes(help), `preset ${preset} shows no explanation "${help}…"`);
          const value = await (await need(session.page.locator('[id$=".maxFrames.control"]').first(), "maxFrames.control")).evaluate(node => (node.value ?? node.querySelector("input")?.value));
          must(value === frames, `preset ${preset} leaves max frames at ${value}, not ${frames}`);
          seen.push({ preset, frames: value });
        }
        const silent = await session.page.locator('[id^="panel:remodeling.parameters/"][id$=".control"]').evaluateAll(nodes => nodes.filter(node => ![node, ...node.querySelectorAll("[aria-describedby]")].some(each => (each.getAttribute("aria-describedby") ?? "").split(/\s+/).some(id => document.getElementById(id)?.textContent.trim().length > 10))).map(node => node.id));
        must(silent.length === 0, `settings without explanation: ${silent.slice(0, 6).join(", ")}`);
        await type(session, "remodeling-parameters.ingest.maxFrames.control", 123);
        const chosen = await (await control(session, "remodeling-parameters.preset.control")).innerText();
        must(/Custom/.test(chosen), `after one changed setting the preset reads "${chosen}", not Custom`);
        return { seen };
      },
    },
    {
      id: "tool-guidance",
      title: "the Quality tab says what to do next after a run",
      async run(state) {
        const session = await openRun(state);
        await session.show("remodeling.qc");
        const items = session.page.locator('[id*="remodeling-qc.next."]');
        await need(items.first(), "remodeling-qc.next (What to do next)");
        return { advice: await items.allInnerTexts() };
      },
    },
    {
      id: "tool-export-formats",
      title: "GLB, OBJ zip, STL, PLY mesh, PLY cloud, 3MF and LAS download and pass an independent parser",
      async run(state) {
        const session = await openRun(state);
        const expected = await counts(session);
        const files = {}, failures = [];
        for (const format of FORMATS) {
          try {
            const bytes = await saveExport(session, format);
            files[format.id] = { bytes: bytes.length, ...(await parsers[format.id](bytes, expected)) };
          } catch (error) {
            failures.push(`${format.id}: ${error.message.slice(0, 300)}`);
          }
        }
        if (files.stl && files.ply) for (let axis = 0; axis < 3; axis++) if (Math.abs(files.stl.extents[axis] / files.ply.extents[axis] - 1000) > 1) failures.push(`STL (mm) over PLY (m) is ${files.stl.extents[axis] / files.ply.extents[axis]} on axis ${axis}`);
        must(failures.length === 0, failures.join(" | "));
        return { expected, files };
      },
    },
    {
      id: "tool-export-cancel",
      title: "a large export shows its progress and Cancel stops it without a download",
      async run(state) {
        const session = await importMesh(state, "export-large", sphere(7));
        await session.show("remodeling.export");
        const downloads = [];
        session.page.on("download", file => downloads.push(file.suggestedFilename()));
        const row = await control(session, "remodeling-export.obj");
        await row.hover();
        await (await need(exportRowActionV1(row, "en-US"), "remodeling-export.obj › Export")).click();
        const status = await need(session.page.locator('[id*="framework.operation."][id$=".status"]').first(), "export progress status (framework.operation.*.status)", 30000);
        const progress = await status.innerText();
        must(/Working/.test(progress), `the export status reads "${progress}"`);
        await (await need(session.page.locator('[id*="framework.operation."][id$=".cancel"]').first(), "export Cancel (framework.operation.*.cancel)", 5000)).click();
        await status.waitFor({ state: "detached", timeout: 60000 }).catch(() => must(false, "the export progress stays after Cancel"));
        await session.page.waitForTimeout(15000);
        must(downloads.length === 0, `the cancelled export still downloaded ${downloads.join(", ")}`);
        return { progress };
      },
    },
    editStep("tool-edit-simplify", "Simplify reduces the triangles, Undo restores", () => sphere(4), "Simplify", { targetTriangles: 1000 }, (before, after) => must(after.triangles < before.triangles && after.triangles <= 1100, `Simplify to 1000 gives ${after.triangles} of ${before.triangles} triangles`)),
    editStep("tool-edit-smooth", "Smooth keeps the counts and evens out the noise, Undo restores", () => sphere(4, 0.08), "Smooth", { iterations: 10 }, (before, after) => {
      must(after.triangles === before.triangles, `Smooth changed the triangles from ${before.triangles} to ${after.triangles}`);
      must(after.spread < before.spread * 0.8, `Smooth leaves the radial spread at ${after.spread} (before ${before.spread})`);
    }),
    editStep("tool-edit-fill-holes", "Fill holes adds the missing triangles, Undo restores", () => holed(sphere(4)), "Fill holes", { maxRimVertices: 64 }, (before, after) => must(after.triangles > before.triangles, `Fill holes leaves ${after.triangles} of ${before.triangles} triangles`)),
    editStep("tool-edit-remove-small", "Remove small parts drops the tetrahedron only, Undo restores", () => merged(sphere(4), box(), tetrahedron()), "Remove small parts", { minTriangles: 8 }, (before, after) => must(after.triangles === before.triangles - 4, `Remove small parts gives ${after.triangles} triangles, expected ${before.triangles - 4}`)),
    editStep("tool-edit-keep-largest", "Keep largest part drops the box and the tetrahedron, Undo restores", () => merged(sphere(4), box(), tetrahedron()), "Keep largest part", {}, (before, after) => must(after.triangles === before.triangles - 16, `Keep largest part gives ${after.triangles} triangles, expected ${before.triangles - 16}`)),
    editStep("tool-edit-flip-normals", "Flip normals turns the volume inside out, Undo restores", () => sphere(4), "Flip normals", {}, (before, after) => {
      must(after.triangles === before.triangles, `Flip normals changed the triangles from ${before.triangles} to ${after.triangles}`);
      must(Math.sign(after.volume) === -Math.sign(before.volume), `Flip normals leaves the signed volume at ${after.volume} (before ${before.volume})`);
    }),
    {
      id: "tool-display-modes",
      title: "Solid, Wireframe, Textured and Normals each draw a different picture",
      async run(state) {
        const session = await openRun(state);
        await foldPanels(session);
        const pictures = [];
        for (const mode of ["Solid", "Wireframe", "Textured", "Normals"]) {
          await measureControl(session, "remodeling-measure-display");
          await choose(session, "remodeling-main/remodeling-measure-display", mode);
          await session.idle({ quiet: 4, timeout: 120 });
          pictures.push({ mode, picture: await modelPicture(session) });
        }
        const shares = {};
        for (let left = 0; left < pictures.length; left++)
          for (let right = left + 1; right < pictures.length; right++) {
            const pair = `${pictures[left].mode}/${pictures[right].mode}`;
            shares[pair] = await changedShare(session, pictures[left].picture, pictures[right].picture);
            must(shares[pair] > 0.005, `${pair} look the same (${(shares[pair] * 100).toFixed(2)} % changed)`);
          }
        return { shares };
      },
    },
    {
      id: "tool-camera-view",
      title: "camera frusta hide and show, and View from camera moves the view to the recovered cameras",
      async run(state) {
        const session = await openRun(state);
        await foldPanels(session);
        const layer = await measureControl(session, "remodeling-measure-layer-cameras");
        must((await layer.getAttribute("aria-pressed")) === "false", "with a result mesh the camera layer is not off by default");
        await setLayer(session, "cameras", true);
        const shown = await modelPicture(session);
        await setLayer(session, "cameras", false);
        const hidden = await changedShare(session, shown, await modelPicture(session));
        must(hidden > 0.001, `hiding the camera layer changes ${(hidden * 100).toFixed(2)} % of the picture`);
        await setLayer(session, "cameras", true);
        const outside = await modelPicture(session);
        const view = await measureControl(session, "remodeling-measure-camera-view");
        await (await measureControl(session, "remodeling-measure-camera-next")).click();
        await session.idle({ quiet: 3, timeout: 60 });
        await view.click();
        await session.idle({ quiet: 4, timeout: 120 });
        must((await view.getAttribute("aria-pressed")) === "true", "View from camera is not shown as pressed");
        const through = await changedShare(session, outside, await modelPicture(session));
        must(through > 0.05, `View from camera changes ${(through * 100).toFixed(2)} % of the picture`);
        const note = await control(session, "remodeling-model.camera");
        const first = await note.innerText();
        await (await measureControl(session, "remodeling-measure-camera-next")).click();
        await session.idle({ quiet: 3, timeout: 60 });
        const second = await note.innerText();
        must(first !== second, `Next camera keeps "${first}"`);
        await (await measureControl(session, "remodeling-measure-camera-previous")).click();
        await session.idle({ quiet: 3, timeout: 60 });
        must((await note.innerText()) === first, `Previous camera shows "${await note.innerText()}", not "${first}"`);
        await view.click();
        return { hidden, through, first, second };
      },
    },
    {
      id: "tool-align-scale",
      title: "two picked points and a typed distance set the scale, Undo restores it",
      async run(state) {
        const session = await importMesh(state, "align-sphere", sphere(4));
        await session.show("remodeling.align");
        await press(session, "remodeling-align.tool.scale", "Pick");
        await foldPanels(session);
        const canvas = await canvasBox(session);
        for (const shift of [-0.06, 0.06]) {
          await session.page.mouse.click(canvas.x + canvas.width * (0.5 + shift), canvas.y + canvas.height * 0.5);
          await session.page.waitForTimeout(2000);
        }
        const prompt = await (await control(session, "remodeling-model.pick")).innerText();
        must(/\(2\/2\)/.test(prompt), `after two clicks the Model window says "${prompt}"`);
        await session.show("remodeling.align");
        const scale = await field(session, "remodeling-align.placement.scale.control");
        const before = await scale.inputValue();
        await type(session, "remodeling-align.distance.control", 5);
        await session.idle({ quiet: 4, timeout: 120 });
        const after = await (await field(session, "remodeling-align.placement.scale.control")).inputValue();
        must(Number(after) > Number(before) * 1.5, `a distance of 5 m leaves the scale at ${after} (before ${before})`);
        await undo(session);
        await session.show("remodeling.align");
        const undone = await (await field(session, "remodeling-align.placement.scale.control")).inputValue();
        must(undone === before, `Undo leaves the scale at ${undone}, not ${before}`);
        return { before, after };
      },
    },
    {
      id: "tool-region-crop",
      title: "a proposed region, narrowed, crops mesh and clouds; Undo restores them",
      async run(state) {
        const session = await openRun(state);
        const before = await counts(session);
        await session.show("remodeling.align");
        await press(session, "remodeling-align.region.propose", "Propose");
        await session.idle({ quiet: 4, timeout: 120 });
        await session.show("remodeling.align");
        const width = Number(await (await field(session, "remodeling-align.region.wx.control")).inputValue());
        must(width > 0, `the proposed region is ${width} wide`);
        await type(session, "remodeling-align.region.wx.control", width / 2);
        await press(session, "remodeling-align.region.crop", "Choose");
        await startEdit(session);
        await finishEdit(session);
        const after = await counts(session);
        must(after.triangles > 0 && after.triangles < before.triangles, `cropping leaves ${after.triangles} of ${before.triangles} triangles`);
        must(after.sparse + after.dense < before.sparse + before.dense, `cropping keeps all ${before.sparse + before.dense} cloud points`);
        await undo(session);
        const undone = await counts(session);
        must(JSON.stringify(undone) === JSON.stringify(before), `Undo gives ${JSON.stringify(undone)}, not ${JSON.stringify(before)}`);
        await session.show("remodeling.align");
        await press(session, "remodeling-align.region.clear", "Remove");
        return { before, after, width };
      },
    },
    {
      id: "tool-face-delete",
      title: "a marquee selects faces, Delete removes exactly those, Undo restores",
      async run(state) {
        const session = await importMesh(state, "faces-sphere", sphere(4));
        const before = await counts(session);
        await armUtility(session, "selectMarquee", "Select faces");
        await stroke(session, [[-0.08, -0.08], [0.08, 0.08]]);
        const selected = await selectedFaces(session);
        must(selected > 0, `the marquee selects nothing: "${await faceNote(session)}"`);
        await session.page.keyboard.press("Delete");
        await finishEdit(session);
        const after = await counts(session);
        must(after.triangles === before.triangles - selected, `deleting ${selected} faces leaves ${after.triangles} of ${before.triangles} triangles`);
        await undo(session);
        const undone = await counts(session);
        must(undone.triangles === before.triangles, `Undo gives ${undone.triangles} triangles, not ${before.triangles}`);
        return { selected, before, after };
      },
    },
    {
      id: "tool-inspection",
      title: "point colouring with legend, depth, confidence and match previews",
      async run(state) {
        const session = await openRun(state);
        await foldPanels(session);
        for (const layer of ["dense", "sparse", "cameras"]) must((await (await measureControl(session, `remodeling-measure-layer-${layer}`)).getAttribute("aria-pressed")) === "false", `with a result mesh the ${layer} layer is not off by default`);
        await setLayer(session, "mesh", false);
        await setLayer(session, "sparse", true);
        const plain = await modelPicture(session);
        const shares = {};
        for (const [colouring, legend] of [["Reprojection error", "Reprojection error: blue"], ["Number of pictures", "Pictures per point"]]) {
          await choose(session, "remodeling-model.point-colours", colouring);
          await session.idle({ quiet: 4, timeout: 120 });
          const said = await (await control(session, "remodeling-model.point-legend")).innerText();
          must(said.includes(legend), `colouring "${colouring}" explains itself as "${said}"`);
          shares[colouring] = await changedShare(session, plain, await modelPicture(session));
          must(shares[colouring] > 0.0005, `colouring "${colouring}" does not change the picture`);
        }
        await openWindow(session, "remodeling-frames");
        for (const [picture, key, legend] of [["Depth", "inspection-legend", "Depth: yellow"], ["Confidence", "inspection-legend", "Confidence: yellow"], ["Matches between two pictures", "pair", "correspondences"]]) {
          await choose(session, "remodeling-frames.picture", picture);
          await session.idle({ quiet: 4, timeout: 120 });
          const empty = at(session, "remodeling-frames.inspection-empty");
          if (await empty.isVisible().catch(() => false)) must(false, `${picture} has nothing to show: ${await empty.innerText()}`);
          const said = await (await control(session, `remodeling-frames.${key}`)).innerText();
          must(said.includes(legend), `${picture} is explained as "${said}"`);
          await need(session.page.locator('[data-surface-id$="remodeling-frames.inspection"]').first(), `remodeling-frames.inspection (${picture} picture)`);
        }
        return { shares };
      },
    },
    {
      id: "tool-empty-state",
      title: "a fresh page says what is missing and offers both imports, in English and German",
      async run(state) {
        const seen = {};
        for (const locale of ["en-US", "de-DE"]) {
          const session = await fresh(state, { locale });
          const texts = TEXTS[locale];
          const first = await session.idle({ quiet: 3, timeout: 120 });
          must(first.includes(texts.empty), `${locale}: the fresh Model window does not say "${texts.empty}"`);
          for (const window of ["remodeling-model", "remodeling-frames"]) {
            if (window === "remodeling-frames") await openWindow(session, "remodeling-frames");
            for (const [id, label] of [["import-photos", texts.photos], ["import-video", texts.video]]) {
              const button = await control(session, `${window}.${id}`);
              must((await button.innerText()).includes(label), `${locale}: ${window}.${id} is not labelled "${label}"`);
              const chooser = session.page.waitForEvent("filechooser", { timeout: 15000 }).then(() => true, () => false);
              await button.click();
              must(await chooser, `${locale}: ${window}.${id} opens no file chooser`);
            }
          }
          seen[locale] = first.slice(0, 200);
          await session.healthy();
        }
        return { seen };
      },
    },
    {
      id: "tool-reload-notice",
      title: "a reload during a run leaves a notice with Start again and Dismiss, in English and German",
      async run(state) {
        const seen = {};
        for (const locale of ["en-US", "de-DE"]) {
          const session = await fresh(state, { example: "synthetic-orbit", locale });
          const texts = TEXTS[locale], { page } = session;
          const running = async () => {
            const deadline = Date.now() + 90000;
            while (!texts.running.test(await session.healthy())) {
              must(Date.now() < deadline, `${locale}: the run does not start`);
              await page.waitForTimeout(500);
            }
          };
          const reload = async () => {
            await page.reload({ timeout: 120000 });
            await page.locator('[id="remodeling.run"]').first().waitFor({ timeout: 120000 });
            await page.waitForTimeout(2000);
            await session.show("remodeling.run");
          };
          await session.show("remodeling.run");
          await (await need(page.locator('[id$="framework.toolRun.ready.toolRunStart"]').first(), "toolRunStart", 60000)).click();
          await running();
          await reload();
          const band = await need(page.locator("[data-semio-interrupted-run]"), "interrupted run notice", 30000);
          const said = await band.innerText();
          must(said.includes(texts.interrupted), `${locale}: the notice reads "${said}"`);
          must((await band.getAttribute("role")) === "status", `${locale}: the notice is not a status region`);
          await need(page.locator("#s-interrupted-run-dismiss"), `interrupted run › ${texts.dismiss}`);
          const restart = await need(page.locator("#s-interrupted-run-restart"), `interrupted run › ${texts.restart}`, 60000);
          if (locale === "en-US") {
            await restart.click();
            await running();
            await band.waitFor({ state: "detached", timeout: 30000 }).catch(() => must(false, "the notice stays after Start again"));
          } else {
            await page.locator("#s-interrupted-run-dismiss").click();
            await reload();
            await page.waitForTimeout(5000);
            must((await band.count()) === 0, "the dismissed notice comes back after a reload");
          }
          seen[locale] = said;
        }
        return { seen };
      },
    },
    {
      id: "tool-accessibility",
      title: "every control has a name; the keyboard alone reaches Import photos and Start",
      async run(state) {
        const session = await fresh(state);
        const failures = await unnamed(session, "first screen");
        for (const id of ["remodeling.media", "remodeling.run", "remodeling.results", "remodeling.parameters", "remodeling.mesh", "remodeling.align", "remodeling.export", "remodeling.qc", "remodeling.calibration", "remodeling.tracks"]) {
          try {
            if (id === "remodeling.qc") await session.show("framework.settings");
            await session.show(id);
            if (id === "remodeling.qc") await need(session.page.locator('[id^="panel:remodeling.qc/"]').first(), "Quality panel contents");
            failures.push(...(await unnamed(session, id)));
          } catch (error) {
            failures.push(error.message);
          }
        }
        const keyboard = await fresh(state);
        await keyboardReach(keyboard.page, "remodeling.media", "the Media tab");
        const mediaTab = await need(keyboard.panel("remodeling.media").first(), "the Media tab");
        if ((await mediaTab.getAttribute("aria-selected")) !== "true" && (await mediaTab.getAttribute("aria-pressed")) !== "true") await keyboard.page.keyboard.press("Enter");
        await keyboard.page.waitForTimeout(1500);
        await need(at(keyboard, "remodeling-media.import-photos"), "Import photos in the Media panel");
        await keyboardReach(keyboard.page, "remodeling-media.import-photos", "Import photos");
        const chooser = keyboard.page.waitForEvent("filechooser", { timeout: 15000 }).then(() => true, () => false);
        await keyboard.page.keyboard.press("Enter");
        must(await chooser, "Enter on Import photos opens no file chooser");
        const runner = await fresh(state, { example: "synthetic-orbit" });
        await keyboardReach(runner.page, "remodeling.run", "the Run tab");
        const runTab = await need(runner.panel("remodeling.run").first(), "the Run tab");
        if ((await runTab.getAttribute("aria-selected")) !== "true" && (await runTab.getAttribute("aria-pressed")) !== "true") await runner.page.keyboard.press("Enter");
        await runner.page.waitForTimeout(1500);
        await need(runner.page.locator('[id$="framework.toolRun.ready.toolRunStart"]').first(), "Start in the Run panel");
        await keyboardReach(runner.page, "framework.toolRun.ready.toolRunStart", "Start");
        await runner.page.keyboard.press("Enter");
        const deadline = Date.now() + 90000;
        while (!TEXTS["en-US"].running.test(await runner.healthy())) {
          must(Date.now() < deadline, "Enter on Start does not start the run");
          await runner.page.waitForTimeout(500);
        }
        must(failures.length === 0, `${failures.length} accessibility checks failed: ${failures.slice(0, 8).join(" | ")}`);
        return {};
      },
    },
    {
      id: "tool-export-options",
      title: "another unit, up axis and texture size arrive in the parsed files as scale, axes and image size",
      async run(state) {
        const session = await openRun(state);
        const references = {};
        for (const format of FORMATS.filter(format => format.id === "ply" || format.id === "ply-cloud")) references[format.id] = bounds(await positionsOf(format.id, await saveExport(session, format)));
        const failures = [], files = {};
        for (const { kind, unit, up, reference } of VARIANTS) {
          try {
            const factor = { m: 1, cm: 100, mm: 1000 }[unit];
            const turn = ([x, y, z]) => (up === "y" ? [x, z, -y] : [x, y, z]).map(value => value * factor);
            const corners = [turn(references[reference].low), turn(references[reference].high)];
            const wanted = bounds(corners.flat());
            const found = bounds(await positionsOf(kind, await variantFile(session, kind, unit, up)));
            const span = Math.max(...wanted.high.map((value, axis) => value - wanted.low[axis]));
            const off = ["low", "high"].some(side => found[side].some((value, axis) => Math.abs(value - wanted[side][axis]) > span * 0.002));
            must(!off, `bounds ${JSON.stringify(found)}, expected ${JSON.stringify(wanted)}`);
            files[`${kind}.${unit}.${up}`] = found;
          } catch (error) {
            failures.push(`${kind} ${unit} ${up}: ${error.message.slice(0, 300)}`);
          }
        }
        for (const [kind, up] of [["obj", "y"], ["glb", "y"]]) {
          try {
            const original = await textureEdge(kind, await saveExport(session, FORMATS.find(format => format.id === kind)));
            must(original > 1024, `the run's texture is only ${original} px, so a smaller size cannot be told apart`);
            const smaller = await textureEdge(kind, await variantFile(session, kind, "m", up, "1024"));
            must(smaller <= 1024, `texture at most 1024 px arrives with ${smaller} px`);
            files[`${kind}.1024`] = { original, smaller };
          } catch (error) {
            failures.push(`${kind} texture: ${error.message.slice(0, 300)}`);
          }
        }
        must(failures.length === 0, failures.join(" | "));
        return { files };
      },
    },
    {
      id: "tool-ground-points",
      title: "three picked points make a tilted slab the level ground, Undo tilts it back",
      async run(state) {
        const session = await importMesh(state, "ground-slab", slab());
        const height = async () => {
          const found = bounds(await positionsOf("ply", await saveExport(session, FORMATS[3])));
          return { size: found.high[2] - found.low[2], nearest: Math.min(Math.abs(found.low[2]), Math.abs(found.high[2])) };
        };
        const before = await height();
        await session.show("remodeling.align");
        await press(session, "remodeling-align.tool.ground", "Pick");
        await foldPanels(session);
        for (const [x, y] of [[-0.05, 0], [0.05, 0], [0, 0.06]]) await clickAt(session, x, y);
        await session.idle({ quiet: 4, timeout: 120 });
        const after = await height();
        must(after.size < 0.15 && after.nearest < 0.02, `after picking the ground the slab spans ${after.size} in z, its face lies at ${after.nearest} (before ${before.size})`);
        await undo(session);
        const undone = await height();
        must(Math.abs(undone.size - before.size) < 0.001, `Undo leaves a z span of ${undone.size}, not ${before.size}`);
        return { before, after };
      },
    },
    {
      id: "tool-origin-point",
      title: "a picked point becomes the origin, Reset returns the model",
      async run(state) {
        const session = await importMesh(state, "origin-slab", slab([10, 10, 10]));
        const around = async () => bounds(await positionsOf("ply", await saveExport(session, FORMATS[3])));
        const holdsZero = found => found.low.every(value => value <= 0.02) && found.high.every(value => value >= -0.02);
        const before = await around();
        must(!holdsZero(before), `the slab already holds the origin: ${JSON.stringify(before)}`);
        await session.show("remodeling.align");
        await press(session, "remodeling-align.tool.origin", "Pick");
        await foldPanels(session);
        await clickAt(session, 0, 0);
        await session.idle({ quiet: 4, timeout: 120 });
        const after = await around();
        must(holdsZero(after), `the origin is not on the model: ${JSON.stringify(after)}`);
        await session.show("remodeling.align");
        await press(session, "remodeling-align.reset", "Reset");
        await session.idle({ quiet: 4, timeout: 120 });
        const reset = await around();
        must(reset.low.every((value, axis) => Math.abs(value - before.low[axis]) < 0.001), `Reset leaves the model at ${JSON.stringify(reset)}`);
        return { before, after };
      },
    },
    {
      id: "tool-ground-auto",
      title: "Detect ground changes the placement, Undo restores it",
      async run(state) {
        const session = await openRun(state);
        await session.show("remodeling.align");
        const before = await values(session, "remodeling-align.placement", PLACEMENT);
        await press(session, "remodeling-align.ground.auto", "Detect");
        await session.idle({ quiet: 4, timeout: 180 });
        await session.show("remodeling.align");
        const after = await values(session, "remodeling-align.placement", PLACEMENT);
        must(after.join() !== before.join(), `Detect ground changes nothing: ${(await session.text()).match(/No ground plane[^.]*\./)?.[0] ?? after.join()}`);
        await undo(session);
        await session.show("remodeling.align");
        const undone = await values(session, "remodeling-align.placement", PLACEMENT);
        must(undone.join() === before.join(), `Undo leaves ${undone.join()}, not ${before.join()}`);
        return { before, after };
      },
    },
    {
      id: "tool-region-handles",
      title: "a handle of the region box drags the region, one Undo returns it",
      async run(state) {
        const session = await openRun(state);
        await session.show("remodeling.align");
        await press(session, "remodeling-align.region.propose", "Propose");
        await session.idle({ quiet: 4, timeout: 120 });
        await session.show("remodeling.align");
        const before = await values(session, "remodeling-align.region", REGION);
        await press(session, "remodeling-align.tool.region", "Pick");
        for (const [x, y] of [[0, -0.07], [0, -0.1], [0, -0.05], [0, -0.13], [0.07, 0.03], [-0.07, 0.03], [0.1, 0.04], [-0.1, 0.04]]) {
          await foldPanels(session);
          await stroke(session, [[x, y], [x * 2, y * 2]]);
          await session.show("remodeling.align");
          const after = await values(session, "remodeling-align.region", REGION);
          if (after.join() === before.join()) continue;
          await undo(session);
          await session.show("remodeling.align");
          const undone = await values(session, "remodeling-align.region", REGION);
          must(undone.join() === before.join(), `one Undo after the drag leaves ${undone.join()}, not ${before.join()}`);
          return { before, after, grabbedAt: [x, y] };
        }
        must(false, "missing control: region box handles (no drag around the box centre changed the region)");
      },
    },
    {
      id: "tool-face-verbs",
      title: "lasso selects faces; grow, invert, clear and connected part change the selection as named",
      async run(state) {
        const total = 5120;
        const session = await importMesh(state, "faces-parts", merged(sphere(4), moved(tetrahedron(), [-1.6, 0, 0])));
        await armUtility(session, "selectLasso", "Lasso faces");
        await stroke(session, [[-0.06, -0.06], [0.06, -0.06], [0.07, 0.05], [0, 0.08], [-0.06, -0.06]]);
        const lasso = await selectedFaces(session);
        must(lasso > 0 && lasso < total, `the lasso selects ${lasso} faces: "${await faceNote(session)}"`);
        await faceKey(session, "Shift+G");
        const grown = await selectedFaces(session);
        must(grown > lasso, `Grow leaves ${grown} of ${lasso} faces`);
        await faceKey(session, "ControlOrMeta+i");
        const inverted = await selectedFaces(session);
        must(inverted === total + 4 - grown, `Invert selects ${inverted}, not ${total + 4 - grown}`);
        await faceKey(session, "Alt+a");
        const cleared = await faceNote(session);
        must(/^Click a face/.test(cleared), `Clear leaves "${cleared}"`);
        await stroke(session, [[-0.04, -0.04], [0.04, 0.04]]);
        await faceKey(session, "l");
        const connected = await selectedFaces(session);
        must(connected === total, `Connected part selects ${connected} faces, the sphere has ${total}`);
        return { lasso, grown, inverted, connected };
      },
    },
    {
      id: "tool-camera-pick",
      title: "a click on a camera frustum selects that camera",
      async run(state) {
        const session = await openRun(state);
        await foldPanels(session);
        await setLayer(session, "mesh", false);
        await setLayer(session, "cameras", true);
        const note = async () => (await at(session, "remodeling-model.camera").isVisible().catch(() => false)) ? at(session, "remodeling-model.camera").innerText() : "";
        const before = await note();
        const canvas = await canvasBox(session);
        for (const radius of [0.3, 0.24, 0.36, 0.18, 0.42])
          for (let turn = 0; turn < 24; turn++) {
            const angle = (turn / 24) * 2 * Math.PI;
            await session.page.mouse.click(canvas.x + canvas.width * (0.5 + radius * Math.cos(angle)), canvas.y + canvas.height * (0.5 + radius * Math.sin(angle)));
            await session.page.waitForTimeout(400);
            const after = await note();
            if (after && after !== before) return { before, after };
          }
        must(false, "missing control: pickable camera frusta (120 clicks around the model selected no camera)");
      },
    },
    {
      id: "tool-match-zoom",
      title: "zooming into a match steps through the matches and returns to both pictures",
      async run(state) {
        const session = await openRun(state);
        await openWindow(session, "remodeling-frames");
        await choose(session, "remodeling-frames.picture", "Matches between two pictures");
        await session.idle({ quiet: 4, timeout: 120 });
        const surface = session.page.locator('[data-surface-id$="remodeling-frames.inspection"]').first();
        const tap = async key => {
          await (await control(session, `remodeling-frames.${key}`)).click();
          await session.idle({ quiet: 3, timeout: 120 });
        };
        const matchNote = async () => (await control(session, "remodeling-frames.match")).innerText();
        const whole = await (await need(surface, "remodeling-frames.inspection")).screenshot();
        await tap("zoom");
        const first = await matchNote();
        must(/^Match 1 of \d+/.test(first), `zoomed, the window says "${first}"`);
        const zoomed = await changedShare(session, whole, await surface.screenshot());
        must(zoomed > 0.05, `zooming changes ${(zoomed * 100).toFixed(2)} % of the picture`);
        await tap("next-match");
        must(/^Match 2 of/.test(await matchNote()), `Next match says "${await matchNote()}"`);
        await tap("previous-match");
        must((await matchNote()) === first, `Previous match says "${await matchNote()}"`);
        await type(session, "remodeling-frames.match-number", 3);
        must(/^Match 3 of/.test(await matchNote()), `match number 3 says "${await matchNote()}"`);
        await tap("whole");
        await need(at(session, "remodeling-frames.zoom"), "remodeling-frames.zoom after Show the whole pictures");
        await tap("next-pair");
        const pair = await (await control(session, "remodeling-frames.pair")).innerText();
        must(/^Pair 2 /.test(pair), `Next pair says "${pair}"`);
        return { zoomed, first, pair };
      },
    },
    {
      id: "tool-viewer-display",
      title: "the read-only viewer draws each display mode, hides cameras and looks through one",
      async run(state) {
        const session = await openRun(state);
        await foldPanels(session);
        await (await need(session.panel("playground.navbar.roles.viewer"), "playground.navbar.roles.viewer")).click();
        await session.idle({ quiet: 5, timeout: 180 });
        const viewer = id => measureControl(session, id, "remodeling-view-model", "remodelingViewModel");
        const settle = () => session.idle({ quiet: 4, timeout: 120 });
        const shot = () => modelPicture(session);
        const pictures = [];
        for (const mode of ["Solid", "Wireframe", "Textured", "Normals"]) {
          await viewer("remodeling-view-display");
          await choose(session, "remodeling-view-model/remodeling-view-display", mode);
          await settle();
          pictures.push({ mode, picture: await shot() });
        }
        for (let left = 0; left < pictures.length; left++)
          for (let right = left + 1; right < pictures.length; right++) must((await changedShare(session, pictures[left].picture, pictures[right].picture)) > 0.005, `viewer: ${pictures[left].mode} and ${pictures[right].mode} look the same`);
        const shown = await shot();
        await (await viewer("remodeling-view-layer-cameras")).click();
        await settle();
        must((await changedShare(session, shown, await shot())) > 0.001, "viewer: hiding the cameras changes nothing");
        await (await viewer("remodeling-view-layer-cameras")).click();
        await (await viewer("remodeling-view-camera-next")).click();
        await settle();
        const outside = await shot();
        const first = await (await control(session, "remodeling-view-model.camera")).innerText();
        await (await viewer("remodeling-view-camera-view")).click();
        await settle();
        must((await changedShare(session, outside, await shot())) > 0.05, "viewer: View from camera does not move the view");
        await (await viewer("remodeling-view-camera-next")).click();
        await settle();
        const second = await (await control(session, "remodeling-view-model.camera")).innerText();
        must(first !== second, `viewer: Next camera keeps "${first}"`);
        return { first, second };
      },
    },
    {
      id: "tool-viewer-previews",
      title: "the read-only viewer shows point colouring, depth, confidence, matches and zoom, and offers no edits",
      async run(state) {
        const session = await openRun(state);
        await foldPanels(session);
        await (await need(session.panel("playground.navbar.roles.viewer"), "playground.navbar.roles.viewer")).click();
        await session.idle({ quiet: 5, timeout: 180 });
        const settle = () => session.idle({ quiet: 4, timeout: 120 });
        const said = async key => (await control(session, `remodeling-view-model.${key}`)).innerText();
        const pick = async (key, option) => {
          await choose(session, `remodeling-view-model.${key}`, option);
          await settle();
        };
        for (const id of ["remodeling.mesh", "remodeling.align", "remodeling.export"]) must(!(await session.panel(id).first().isVisible().catch(() => false)), `the viewer offers the editor panel ${id}`);
        must((await session.page.getByText("Import photos", { exact: true }).count()) === 0, "the viewer offers an import");
        await pick("point-colours", "Reprojection error");
        must((await said("point-legend")).includes("Reprojection error: blue"), "viewer: no legend for the reprojection error");
        await pick("picture", "Depth");
        must((await said("inspection-legend")).includes("Depth: yellow"), "viewer: no depth legend");
        const first = await said("view");
        await (await control(session, "remodeling-view-model.next-view")).click();
        await settle();
        must((await said("view")) !== first, `viewer: Next depth picture keeps "${first}"`);
        await pick("picture", "Confidence");
        must((await said("inspection-legend")).includes("Confidence: yellow"), "viewer: no confidence legend");
        await pick("picture", "Matches between two pictures");
        must((await said("pair")).includes("correspondences"), "viewer: no matched pair");
        await (await control(session, "remodeling-view-model.zoom")).click();
        await settle();
        const zoomed = await said("match");
        must(/^Match 1 of/.test(zoomed), `viewer: zoomed, it says "${zoomed}"`);
        return { first, zoomed };
      },
    },
    {
      id: "tool-german-panels",
      title: "the new panels in German keep no English label and cut no text off",
      async run(state) {
        const ids = ["remodeling.parameters", "remodeling.mesh", "remodeling.align", "remodeling.export", "remodeling.qc"];
        const read = {}, failures = [];
        for (const locale of ["en-US", "de-DE"]) {
          const session = await openRun(state, { locale });
          read[locale] = {};
          for (const id of ids) {
            try {
              read[locale][id] = await panelWords(session, id);
            } catch (error) {
              failures.push(`${locale} ${id}: ${error.message.slice(0, 200)}`);
            }
          }
        }
        for (const id of ids) {
          const english = read["en-US"][id], german = read["de-DE"][id];
          if (!english || !german) continue;
          const known = new Set(english.texts);
          const left = german.texts.filter(text => known.has(text) && (text.match(/[A-Za-z0-9]*[A-Za-z]{3,}[A-Za-z0-9]*/g) ?? []).some(word => !SHARED_WORDS.has(word.toLowerCase())));
          if (left.length) failures.push(`${id} stays English: ${left.slice(0, 5).join(" / ")}`);
          if (german.clipped.length) failures.push(`${id} cuts off: ${german.clipped.slice(0, 5).join(" / ")}`);
        }
        must(failures.length === 0, failures.join(" | "));
        return { panels: ids };
      },
    },
    {
      id: "tool-retake-advice",
      title: "three unrelated pictures among the orbit are named by number as the ones to take again",
      async run(state) {
        const bad = [4, 17, 30];
        const session = await fresh(state);
        const header = readFileSync(orbitFrames[0]);
        const size = { width: header.readUInt32BE(16), height: header.readUInt32BE(20) };
        const name = index => `retake-${String(index).padStart(2, "0")}.png`;
        const unrelated = await paint(session, bad.map(index => ({ ...size, type: "image/png", seed: 4000 + index, name: name(index) })));
        const files = orbitFrames.map((path, index) => {
          if (bad.includes(index)) return unrelated[bad.indexOf(index)];
          const copy = join(out, name(index));
          writeFileSync(copy, readFileSync(path));
          return copy;
        });
        await session.show("remodeling.media");
        await session.importFiles("Import photos", files);
        await session.awaitPhotos(36);
        await session.idle({ quiet: 5, timeout: 600 });
        await reconstruct(session);
        await dismissRun(session);
        await session.show("remodeling.qc");
        const advice = await need(session.page.locator('[id*="remodeling-qc.next.retake-pictures"]').first(), "remodeling-qc.next.retake-pictures (advice naming the pictures)");
        const said = await advice.innerText();
        const named = (/\(numbers ([\d, …]+)\)/.exec(said)?.[1].match(/\d+/g) ?? []).map(Number);
        must(named.join() === bad.join(), `the advice names pictures ${named.join()}, the unrelated ones are ${bad.join()}: "${said}"`);
        return { said };
      },
    },
  ];
}
