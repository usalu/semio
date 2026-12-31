import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { exportCatalogFromTransfer } from "./🧪️catalog-transfer-download.ts";
import { savedDocumentReceipt } from "./🧪️browser-saved-document.ts";
import { blake3 } from "@noble/hashes/blake3.js";
import { writeByteFile } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { readFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { chromium, type Locator, type Page } from "playwright";
import validator from "gltf-validator";
import { Document, Logger, NodeIO } from "@gltf-transform/core";
import { unzipSync, zipSync } from "fflate";
import set from "lodash/set";
import { meshAssetTransportUrl, parseMeshDeliveryCatalog, resolveMeshAsset } from "@semio-tech/assets/mesh";
import { block3dSnapshotFromJsonText, block3dSnapshotToJsonText } from "../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";

const fixture = JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧩️puzzle/📋️catalog.json", import.meta.url), "utf8"));
const source = JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📃️change-object-kind-description/🧪️rewrites/🔣️.before.json", import.meta.url), "utf8"));
const closureCases = JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/catalog-closure.json", import.meta.url), "utf8")).fileReplacement;
source.objectKind = { ...fixture.source.objectKind, variant: null, id: "catalog-exchange-witness", label: "Catalog exchange witness" };
source.representations = fixture.source.representations.slice(0, 2).map((row: object) => ({ ...row, attributes: [] }));
source.vortices = fixture.source.vortices;
source.attributes = fixture.source.attributes;
source.authors = fixture.source.authors;
source.compatibility = fixture.source.compatibility;
const authored = Buffer.from(block3dSnapshotToJsonText(await block3dSnapshotFromJsonText(JSON.stringify(source))));
const [primary, alternate] = fixture.wire.objectKinds[0].representations.slice(1);
const binary = (url: string) => Buffer.from(url.slice(url.indexOf(",") + 1), "base64");
const zipEntry = "snapshot.json";
const archived = Buffer.from(zipSync({ [zipEntry]: authored }, { level: 6 }));
const archiveContract = JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🗜️document-zip.json", import.meta.url), "utf8"));
const documentCases = archiveContract.jsonDocumentCases;
const sharedMesh = archiveContract.catalogSharedMesh as { id: string; name: string; meshUrl: string; primitives: number; triangles: number };
const repo = new URL("../../../../../../../", import.meta.url);
const meshCatalogPath = "🧰️framework/🔨️modules/🖼️assets/🥽️mesh/📇️catalog.json";
const meshCatalog = parseMeshDeliveryCatalog(await Bun.file(new URL(meshCatalogPath, repo)).json(),
  path => JSON.parse(readFileSync(new URL(path, repo), "utf8")));
const sharedTransport = meshAssetTransportUrl(sharedMesh.meshUrl, meshCatalog);
const sharedMeshBytes = Buffer.from(await readFile(new URL(resolveMeshAsset(sharedMesh.meshUrl, meshCatalog).source, repo)));
const sharedDigest = createHash("sha256").update(sharedMeshBytes).digest("hex");
const sharedSource = {
  ...source,
  objectKind: { ...source.objectKind, id: sharedMesh.id, name: sharedMesh.name, label: sharedMesh.name },
  representations: [source.representations[0], { ...source.representations[1], meshUrl: sharedMesh.meshUrl }],
};
const sharedAuthored = Buffer.from(block3dSnapshotToJsonText(await block3dSnapshotFromJsonText(JSON.stringify(sharedSource))));

const rejectedDocuments = documentCases.filter((entry: { accepted: boolean }) => !entry.accepted)
  .map(({ id, prefix, extraDepth, suffix }: { id: string; prefix: string; extraDepth: number; suffix: string }) => {
    const deep = extraDepth ? `"unknown":${"[".repeat(extraDepth)}null${"]".repeat(extraDepth)},` : "";
    const text = Buffer.from(`{${prefix}${deep}${authored.toString("utf8").trimStart().slice(1)}${suffix}`);
    const zip = Buffer.from(zipSync({ [zipEntry]: text }, { level: 6 }));
    return { id, text, zip };
  });
const zipped = JSON.parse(authored.toString("utf8"));
zipped.representations[1].meshUrl = alternate.url;
zipped.meta.description = archiveContract.mountedArchiveReading.descriptionSample.repeat(archiveContract.mountedArchiveReading.descriptionRepeat);
const zippedSnapshot = Buffer.from(block3dSnapshotToJsonText(await block3dSnapshotFromJsonText(JSON.stringify(zipped))));
const validZip = Buffer.from(zipSync({ [zipEntry]: zippedSnapshot }, { level: 6 }));
const trailingZip = appendCompressedMemberByte(archived);
const corruptZip = Buffer.from(validZip);
const corruptCentral = corruptZip.readUInt32LE(corruptZip.length - 6);
const corruptCrc = (corruptZip.readUInt32LE(14) ^ 1) >>> 0;
corruptZip.writeUInt32LE(corruptCrc, 14);
corruptZip.writeUInt32LE(corruptCrc, corruptCentral + 16);

function appendCompressedMemberByte(archive: Buffer) {
  const end = archive.length - 22;
  const central = archive.readUInt32LE(end + 16);
  assert.equal(archive.readUInt32LE(central), 0x02014b50);
  assert.equal(archive.readUInt32LE(end), 0x06054b50);
  assert.equal(archive.readUInt16LE(8), 8);
  const expanded = Buffer.concat([archive.subarray(0, central), Buffer.from([0]), archive.subarray(central)]);
  expanded.writeUInt32LE(archive.readUInt32LE(18) + 1, 18);
  expanded.writeUInt32LE(archive.readUInt32LE(central + 20) + 1, central + 21);
  expanded.writeUInt32LE(central + 1, end + 17);
  return expanded;
}

const blockWorld = '[data-surface-id="window:block3d-world"]';
const puzzleWorld = '[data-slot="window"][id="puzzle3d-main"] [data-instances-json]';
const pickMessage = "The browser did not open the file chooser. Select “Try again” to pick a file.";

type Transfer = { name: string; mimeType: string; buffer: Buffer };

async function installImportLogpoints(page: Page, origin: URL) {
  if (process.env.SEMIO_CLOSURE_ROSTER_BUNDLE) {
    const source = await readFile(process.env.SEMIO_CLOSURE_ROSTER_BUNDLE, "utf8");
    const anchor = "loadAppDocumentArchive:(u,f,h,p)=>d(u).loadDocumentArchive(f,h,p)";
    const index = source.indexOf(anchor);
    assert.ok(index >= 0 && source.indexOf(anchor, index + 1) < 0);
    const offset = index + anchor.indexOf("d(u)");
    const prefix = source.slice(0, offset);
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Debugger.enable");
    const condition = `(console.info("catalog-file-timeline "+JSON.stringify({kind:"archive-roster",detail:{keys:Object.keys(f||{}),parentPackType:typeof f?.parent_pack,parentPackBytes:f?.parent_pack?.length,parentSprBytes:f?.parent_spr?.length,members:Array.isArray(f?.members)?f.members.map(m=>({reference:m.reference,owner:m.owner})):null}})),false)`;
    await cdp.send("Debugger.setBreakpointByUrl", { urlRegex: "chunk-CmAi0MRs\\.js(?:\\?.*)?$", lineNumber: prefix.split("\n").length - 1, columnNumber: prefix.length - prefix.lastIndexOf("\n") - 1, condition });
    return;
  }
  if (process.env.SEMIO_PUZZLE3D_CDP_IMPORT_TRACE !== "1") return;
  const bundle = new URL("/assets/chunk-9r8lo3-m.js", origin);
  const response = await page.request.get(bundle.href, { maxRedirects: 0 });
  assert.ok(response.ok(), "The traced bundle must be present in the served candidate");
  const source = await response.text();
  const points = [
    { anchor: "const Be=async()=>E===null?T.handle.readAppDocumentArchive", kind: "route", detail: '{actor:E===null?"plugin":"direct",picked:W!==void 0,hasPick:D!==void 0,landings:Ne.length}' },
    { anchor: "if(K?.drop(),ne.signal.aborted)return;const de=xT(le,ee)", kind: "catch", detail: '{name:typeof le?.name==="string"?le.name:"",code:typeof le?.code==="string"?le.code:"",message:typeof le?.message==="string"&&/^[a-z0-9._:-]{1,120}$/i.test(le.message)?le.message:"[redacted]",aborted:ee.aborted}' },
    { anchor: 'ne.signal.aborted||(K?.drop(),ke==="unchanged"', kind: "outcome", detail: '{outcome:ke,feedback:Ye,landings:Ne.length,owner:j()}' },
  ];
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Debugger.enable");
  for (const point of points) {
    const offset = source.indexOf(point.anchor);
    assert.ok(offset >= 0 && source.indexOf(point.anchor, offset + 1) < 0, "exact installed bundle anchor");
    const prefix = source.slice(0, offset), lineNumber = prefix.split("\n").length - 1;
    const columnNumber = prefix.length - (prefix.lastIndexOf("\n") + 1);
    const condition = `(console.info("catalog-file-timeline "+JSON.stringify({ms:Math.round(performance.now()),kind:${JSON.stringify(point.kind)},detail:${point.detail}})),false)`;
    await cdp.send("Debugger.setBreakpointByUrl", { urlRegex: "chunk-9r8lo3-m\\.js(?:\\?.*)?$", lineNumber, columnNumber, condition });
  }
}


function local(value: string) {
  const url = new URL(value);
  assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(url.hostname));
  return url;
}

async function palette(page: Page, world: Locator, id: string, search: string) {
  await world.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await dialog.getByRole("combobox").fill(search, { timeout: 8000 });
  return dialog.locator(`[data-command-item-id$=".${id}"]`);
}

async function pick(page: Page, world: Locator, file: Transfer) {
  const mesh = file.mimeType === "model/gltf-binary";
  const command = await palette(page, world, mesh ? "openImportMesh" : "openImportSnapshot", mesh ? "Import Mesh" : "Import");
  await command.waitFor({ timeout: 15_000 });
  const pending = page.waitForEvent("filechooser", { timeout: 20_000 });
  const blocked = page.getByText(pickMessage, { exact: true })
    .waitFor({ state: "visible", timeout: 8000 }).then(() => true, () => false);
  await command.click();
  const first = await Promise.race([pending.then(value => ({ value })), blocked.then(retry => ({ retry }))]);
  if ("retry" in first && first.retry) await page.getByRole("button", { name: "Try again", exact: true }).click();
  const chooser = "value" in first ? first.value : await pending;
  await page.evaluate(name => console.info("catalog-file-timeline " + JSON.stringify({
    ms: Math.round(performance.now()), kind: "picked", detail: name,
  })), file.name);
  await chooser.setFiles(file);
}

async function refusedZip(page: Page, file: string) {
  const match = page.locator("[data-semio-transient-notice]").filter({ hasText: new RegExp(
    `(?:The file could not be read; the document is unchanged\\.|“${file.replaceAll(".", "\\.")}” could not be opened as a document\\.)`,
  ) });
  await match.waitFor({ state: "visible", timeout: 15_000 });
  await match.getByRole("button", { name: /^Close:/ }).click({ timeout: 5000 });
}

async function mount(page: Page, url: URL, selector: string) {
  assert.ok((await page.goto(url.href))?.ok());
  await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  const world = page.locator(`${selector}:visible`).first();
  await world.locator("canvas").first().waitFor({ timeout: 45_000 });
  await page.locator("[data-semio-transient-notice]").filter({ hasText: /Opening example/ })
    .waitFor({ state: "hidden", timeout: 45_000 });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  return world;
}

async function seeMesh(page: Page, address: string) {
  try {
    await page.waitForFunction(({ selector, address }) => [...document.querySelectorAll(selector)].some(world =>
      JSON.parse(world.getAttribute("data-meshes-json") ?? "[]").some((entry: { url?: string }) => entry.url === address)
    ), { selector: blockWorld, address }, { timeout: 12_000 });
  } catch (error) {
    const snapshot = await page.evaluate(selector => ({
      meshes: [...document.querySelectorAll(selector)].map(world => JSON.parse(world.getAttribute("data-meshes-json") ?? "[]")
        .map((entry: { id: string; url?: string }) => ({ id: entry.id, urlHead: entry.url?.slice(0, 70), length: entry.url?.length }))),
      notices: [...document.querySelectorAll('[role="alert"], [role="status"], [data-semio-transient-notice]')].map(node => node.textContent?.trim().slice(0, 400)),
      scene: document.body.innerText.slice(-1000),
    }), blockWorld);
    console.error(JSON.stringify(snapshot));
    throw error;
  }
}

async function downloadCatalog(page: Page, world: Locator, transfer = false) {
  const button = await palette(page, world, transfer ? "exportSnapshot" : "exportPuzzleCatalog", transfer ? "Export" : "Export Puzzle Catalog");
  await button.waitFor({ timeout: 15_000 });
  const download = transfer ? await exportCatalogFromTransfer(page, button) : await (async () => {
    const pending = page.waitForEvent("download", { timeout: 25_000 });
    await button.click();
    return pending;
  })();
  const stream = await download.createReadStream();
  assert.ok(stream);
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  const name = download.suggestedFilename();
  return { name, mimeType: name.endsWith(".zip") ? "application/zip" : "application/json", buffer: Buffer.concat(chunks) };
}

async function catalogFixtureGlb(vertices: readonly number[], padding: string) {
  const document = new Document();
  const buffer = document.createBuffer();
  const coordinates = document.createAccessor().setType("VEC3").setArray(new Float32Array(vertices)).setBuffer(buffer);
  const primitive = document.createPrimitive().setAttribute("POSITION", coordinates);
  const node = document.createNode().setMesh(document.createMesh().addPrimitive(primitive));
  document.getRoot().setDefaultScene(document.createScene().addChild(node));
  document.getRoot().setExtras({ padding });
  return Buffer.from(await new NodeIO().writeBinary(document));
}

async function storedPlacementGlb() {
  const mesh = await catalogFixtureGlb([0, 0, 0, 3, 0, 0, 0, 2, 0], "p".repeat(513 * 1024));
  assert.equal((await validator.validateBytes(mesh)).issues.numErrors, 0);
  return mesh;
}

async function portableCatalogFixture() {
  const law = archiveContract.portableCatalog;
  const glb = await catalogFixtureGlb(law.mesh.vertices, "x".repeat(law.mesh.paddingBytes));
  const result = await validator.validateBytes(glb, { uri: "Portable.glb" });
  assert.equal(result.issues.numErrors, 0);
  const url = `data:model/gltf-binary;base64,${glb.toString("base64")}`;
  assert.ok(url.length > law.manifestLimit);
  assert.ok(glb.length <= law.meshLimit);
  const label = "Portable catalog witness";
  const authored = {
    ...source,
    objectKind: { ...source.objectKind, id: "portable-catalog-witness", name: label, label, variant: fixture.metadataTransfer.variant },
    representations: [
      source.representations[0],
      { ...source.representations[1], meshUrl: url, attributes: fixture.metadataTransfer.representationAttributes },
      { ...source.representations[1], id: "shared", name: "Shared", meshUrl: law.portableUrl },
      { ...source.representations[1], id: "portable-alternate", name: "Portable alternate", meshUrl: url },
    ],
  };
  return { label, law, glb, url, metadata: fixture.metadataTransfer, snapshot: Buffer.from(block3dSnapshotToJsonText(await block3dSnapshotFromJsonText(JSON.stringify(authored)))) };
}

async function independentPortableCatalog() {
  const carrier = await portableCatalogFixture();
  const kind = structuredClone(fixture.wire.objectKinds[0]);
  kind.id = "portable-catalog-witness";
  kind.name = carrier.label;
  kind.label = carrier.label;
  kind.variant = fixture.metadataTransfer.variant;
  const paths = carrier.law.ordinals.map((ordinal: number) => "meshes/" + ordinal + ".glb");
  kind.representations = [
    kind.representations[0],
    { ...kind.representations[1], url: "semio-catalog:" + paths[0], attributes: fixture.metadataTransfer.representationAttributes },
    { ...kind.representations[1], id: "shared", name: "Shared", url: carrier.law.portableUrl },
    { ...kind.representations[2], url: "semio-catalog:" + paths[1] },
  ];
  const archive = (misplaced: boolean): Transfer => {
    const objectKinds = [structuredClone(kind)];
    if (misplaced) objectKinds[0].representations[1].url = "semio-catalog:" + paths[1];
    const manifest = new TextEncoder().encode(JSON.stringify({ ...fixture.wire, objectKinds }));
    const buffer = Buffer.from(zipSync({ "catalog.json": manifest, [paths[0]]: carrier.glb, [paths[1]]: carrier.glb }, { level: 0 }));
    assert.ok(buffer.length > carrier.law.manifestLimit && buffer.length <= carrier.law.archiveLimit);
    return { name: misplaced ? "misplaced.puzzle-catalog.zip" : "independent.puzzle-catalog.zip", mimeType: "application/zip", buffer };
  };
  return { carrier, valid: archive(false), misplaced: archive(true) };
}

async function pickStoredCatalogMesh(page: Page, world: Locator, name: string, mesh: Buffer) {
  await pick(page, world, { name: `${name}.glb`, mimeType: "model/gltf-binary", buffer: mesh });
  await page.waitForFunction(({ selector, size }) => {
    const rows = [...document.querySelectorAll(selector)].flatMap(world =>
      JSON.parse(world.getAttribute("data-meshes-json") ?? "[]") as { url?: string }[]);
    return rows.some(({ url }) => url?.startsWith("semio-blob:") && url.endsWith(`:${size}b`));
  }, { selector: blockWorld, size: mesh.length }, { timeout: 20_000 });
}

async function verifyPortableCatalog(page: Page, world: Locator, consumer?: URL) {
  const fixture = await portableCatalogFixture();
  await pick(page, world, { name: "portable.block3d.json", mimeType: "application/json", buffer: fixture.snapshot });
  await seeMesh(page, fixture.url);
  const meshName = "StoredCatalogWitness";
  const mesh = await catalogFixtureGlb(fixture.law.mesh.vertices, "r".repeat(512 * 1024 + 1));
  assert.equal((await validator.validateBytes(mesh)).issues.numErrors, 0);
  await pickStoredCatalogMesh(page, world, meshName, mesh);
  const file = await downloadCatalog(page, world, true);
  assert.match(file.name, /\.puzzle-catalog\.zip$/);
  assert.ok(file.buffer.length <= fixture.law.archiveLimit);
  const members = unzipSync(file.buffer);
  const paths = fixture.law.ordinals.map((ordinal: number) => `meshes/${ordinal}.glb`);
  assert.ok(members["catalog.json"].byteLength <= fixture.law.manifestLimit);
  const manifest = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(members["catalog.json"]));
  assert.equal(manifest.objectKinds[0].label, fixture.label);
  assert.equal(manifest.objectKinds[0].variant, fixture.metadata.variant);
  const rows = manifest.objectKinds[0].representations;
  const stored = rows.find((row: { name: string }) => row.name === meshName);
  assert.ok(stored, "The retained mesh must occur in the generic Transfer catalog");
  assert.match(stored.url, /^semio-catalog:meshes\/\d+\.glb$/);
  const storedPath = stored.url.slice("semio-catalog:".length);
  assert.deepEqual(Object.keys(members), ["catalog.json", ...paths, storedPath]);
  assert.deepEqual(Buffer.from(members[storedPath]), mesh);
  assert.equal(rows[0].url, "");
  assert.deepEqual(rows[1].attributes, fixture.metadata.representationAttributes);
  assert.equal(rows[2].url, fixture.law.portableUrl);
  fixture.law.ordinals.forEach((ordinal: number, index: number) => {
    assert.equal(rows[ordinal].url, `semio-catalog:${paths[index]}`);
    assert.deepEqual(Buffer.from(members[paths[index]]), fixture.glb);
  });
  console.log(`Block3D downloaded ${file.buffer.length} portable ZIP bytes via Transfer, including exact inline and stored GLBs`);
  if (!consumer) return;
  await verifyPuzzle(await page.context().newPage(), consumer, file, fixture);

  const id = "stored-catalog-witness";
  const label = "Stored catalog placement witness";
  const document = {
    ...source,
    objectKind: { ...source.objectKind, id, label, name: label },
    representations: [source.representations[0]],
  };
  const snapshot = block3dSnapshotToJsonText(await block3dSnapshotFromJsonText(JSON.stringify(document)));
  const placementMesh = await storedPlacementGlb();
  await pick(page, world, { name: "stored-only.block3d.json", mimeType: "application/json", buffer: Buffer.from(snapshot) });
  await page.waitForFunction(({ selector, previousUrl }) => {
    const world = [...document.querySelectorAll(selector)].find(node => node.getClientRects().length > 0);
    if (!world?.querySelector("canvas") || document.querySelector("[data-semio-document-switch]")) return false;
    const rows = JSON.parse(world.getAttribute("data-meshes-json") ?? "[]") as { url?: string }[];
    return !rows.some(row => row.url === previousUrl);
  }, { selector: blockWorld, previousUrl: fixture.url }, { timeout: 20_000 });
  await pickStoredCatalogMesh(page, world, meshName, placementMesh);
  const storedOnly = await downloadCatalog(page, world, true);
  const archive = unzipSync(storedOnly.buffer);
  assert.deepEqual(Object.keys(archive), ["catalog.json", "meshes/1.glb"]);
  assert.deepEqual(Buffer.from(archive["meshes/1.glb"]), placementMesh);
  const storedKind = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(archive["catalog.json"])).objectKinds[0];
  assert.equal(storedKind.id, id);
  assert.deepEqual(storedKind.representations.map((row: { url: string }) => row.url), ["", "semio-catalog:meshes/1.glb"]);
  const url = `data:model/gltf-binary;base64,${placementMesh.toString("base64")}`;
  await verifyPuzzle(await page.context().newPage(), consumer, storedOnly, { label, url, glb: placementMesh });
}

async function verifyMeshTransport(page: Page, origin: URL) {
  const url = new URL(sharedTransport, origin);
  assert.equal(url.origin, origin.origin);
  const response = await page.request.get(url.href);
  assert.ok(response.ok(), `The receiving origin must deliver ${sharedMesh.meshUrl}`);
  const actual = createHash("sha256").update(await response.body()).digest("hex");
  assert.equal(actual, sharedDigest);
}

type PuzzleCatalogCarrier = { label: string; url: string; glb?: Buffer };

function archiveMeshRoot(mesh: Uint8Array): string {
  const chunkBytes = 65_536;
  assert.ok(mesh.byteLength > 0 && mesh.byteLength <= 3 * 1024 * 1024);
  const children: Uint8Array[] = [];
  for (let from = 0; from < mesh.byteLength; from += chunkBytes) {
    children.push(blake3(mesh.subarray(from, from + chunkBytes)));
  }
  const root = children.length === 1 ? children[0] : blake3(Buffer.concat(children));
  return Buffer.from(root).toString("hex");
}

async function verifyPuzzle(
  page: Page,
  consumer: URL,
  file: Transfer,
  carrier: PuzzleCatalogCarrier = { label: source.objectKind.label, url: primary.url },
  refused?: Transfer,
) {
  const bytes = carrier.glb?.byteLength;
  const digest = carrier.glb && createHash("sha256").update(carrier.glb).digest("hex");
  const meshRoot = carrier.glb && archiveMeshRoot(carrier.glb);
  const expectedMeshUrl = meshRoot ? "semio-blob:" + meshRoot + ":" + bytes + "b" : carrier.url;
  if (bytes && digest) {
    await page.addInitScript(({ bytes, digest }) => {
      const createObjectURL = URL.createObjectURL.bind(URL);
      URL.createObjectURL = value => {
        const url = createObjectURL(value);
        if (value instanceof Blob && value.size === bytes) {
          void value.arrayBuffer()
            .then(buffer => crypto.subtle.digest("SHA-256", buffer))
            .then(hash => {
              const actual = Array.from(new Uint8Array(hash), byte => byte.toString(16).padStart(2, "0")).join("");
              if (actual === digest) document.documentElement.setAttribute("data-catalog-verified-glb", actual);
            });
        }
        return url;
      };
    }, { bytes, digest });
  }

  const destination = new URL(consumer);
  destination.searchParams.set("plugin", "puzzle3d");
  const world = await mount(page, destination, puzzleWorld);
  const baseline = await world.evaluate(node => JSON.parse(node.getAttribute("data-instances-json") ?? "[]").map((row: { id: string }) => row.id) as string[]);
  assert.ok(baseline.length > 0, "Puzzle must have a scene to preserve");
  if (refused) {
    const before = await world.getAttribute("data-instances-json");
    await pick(page, world, refused);
    await page.locator("[data-semio-transient-notice], [role=alert]").filter({ hasText: "Could not read the Puzzle 3D catalog or its mesh attachments." }).first().waitFor({ timeout: 30_000 });
    assert.equal(await world.getAttribute("data-instances-json"), before);
  }
  await pick(page, world, file);
  const row = page.getByText(carrier.label, { exact: true }).filter({ visible: true }).first();
  if (!await row.isVisible()) {
    await page.locator('button[data-slot="panel-tab-button"][id="framework.panel.catalogue"]:visible').first().click({ timeout: 15_000 });
  }
  await row.waitFor({ timeout: 30_000 });
  if (meshRoot) await savedDocumentReceipt(page, [meshRoot]);
  const afterImport = await world.evaluate(node => JSON.parse(node.getAttribute("data-instances-json") ?? "[]").map((entry: { id: string }) => entry.id) as string[]);
  assert.deepEqual(afterImport.slice().sort(), baseline.slice().sort(), "The file must preserve placed objects");
  await row.click();
  const placed = await page.waitForFunction(({ selector, baseline, expectedMeshUrl }) => {
    const world = [...document.querySelectorAll(selector)].find(node => node.getClientRects().length > 0);
    const meshes = JSON.parse(world?.getAttribute("data-meshes-json") ?? "[]") as { id: string; url?: string }[];
    const instances = JSON.parse(world?.getAttribute("data-instances-json") ?? "[]") as { id: string; meshId: string; provisional?: boolean }[];
    for (const instance of instances) {
      if (baseline.includes(instance.id) || instance.provisional) continue;
      const meshUrl = meshes.find(mesh => mesh.id === instance.meshId)?.url;
      if (meshUrl === expectedMeshUrl) {
        return { id: instance.id, url: meshUrl };
      }
    }
  }, { selector: puzzleWorld, baseline, expectedMeshUrl }, { timeout: 30_000 });
  const instance = await placed.jsonValue();
  assert.ok(instance, "Puzzle must place the first playable catalog mesh");
  if (instance.url.startsWith("semio-blob:")) {
    assert.ok(digest, "The retained mesh must have an independent SHA-256 witness");
    await page.locator(`html[data-catalog-verified-glb="${digest}"]`).waitFor({ state: "attached", timeout: 30_000 });
  }
  const marker = await page.waitForFunction(({ selector, objectId }) => {
    const world = [...document.querySelectorAll(selector)].find(node => node.getClientRects().length > 0);
    const vortices = JSON.parse(world?.getAttribute("data-vortices-json") ?? "[]") as {
      objectId: string; position: number[]; direction: number[]; radius: number; vortexKind: string;
    }[];
    return vortices.find(vortex => vortex.objectId === objectId);
  }, { selector: puzzleWorld, objectId: instance.id }, { timeout: 15_000 });
  const anchor = await marker.jsonValue();
  assert.ok(anchor, "Puzzle must display the imported mesh anchor");
  const expected = fixture.wire.objectKinds[0].vortices[0];
  assert.deepEqual(anchor.position, expected.point);
  assert.deepEqual(anchor.direction, expected.direction);
  assert.equal(anchor.radius, expected.radius);
  assert.equal(anchor.vortexKind, expected.vortexKind);
  if (carrier.url === sharedMesh.meshUrl) await verifyMeshTransport(page, consumer);
  console.log(`Puzzle3D placed ${carrier.label} with its authored anchor and preserved the existing scene`);
}

if (process.env.SEMIO_PUZZLE3D_CHECK_FIXTURE === "1") {
  const portable = await independentPortableCatalog();
  const portableMesh = portable.carrier.glb;
  const portableReference = await writeByteFile(portableMesh.length, async (from, to) => portableMesh.subarray(from, to), async () => {});
  assert.equal(archiveMeshRoot(portableMesh), portableReference.root);
  console.log("The independent BLAKE3 tree matches the stored Puzzle3D root " + portableReference.root);
  const retained = await catalogFixtureGlb(portable.carrier.law.mesh.vertices, "r".repeat(512 * 1024 + 1));
  assert.ok(retained.length > 512 * 1024);
  assert.equal((await validator.validateBytes(retained)).issues.numErrors, 0);
  const placement = await storedPlacementGlb();
  assert.ok(placement.length > 512 * 1024 && placement.length !== retained.length);
  console.log(`Khronos validated the ${portable.carrier.glb.length}-byte portable GLB and the ${retained.length}- and ${placement.length}-byte retained witnesses`);
  const decoded = await block3dSnapshotFromJsonText(authored.toString("utf8"));
  assert.equal((await block3dSnapshotFromJsonText(sharedAuthored.toString("utf8"))).representations[1].meshUrl, sharedMesh.meshUrl);
  const asset = await new NodeIO().setLogger(new Logger(Logger.Verbosity.ERROR)).readBinary(sharedMeshBytes);
  const primitives = asset.getRoot().listMeshes().flatMap(mesh => mesh.listPrimitives());
  assert.equal(primitives.length, sharedMesh.primitives);
  const triangles = primitives.reduce((total, primitive) => {
    assert.equal(primitive.getMode(), 4);
    return total + (primitive.getIndices()?.getCount() ?? primitive.getAttribute("POSITION")?.getCount() ?? 0) / 3;
  }, 0);
  assert.equal(triangles, sharedMesh.triangles);
  const sharedReport = await validator.validateBytes(sharedMeshBytes);
  assert.equal(sharedReport.issues.numErrors, 0, JSON.stringify(sharedReport.issues.messages));

  assert.equal(decoded.objectKind.id, source.objectKind.id);
  assert.equal(decoded.representations[1].meshUrl, primary.url);
  for (const test of closureCases.cases) {
    const value = JSON.parse(authored.toString("utf8"));
    if (test.path) set(value, test.path.slice(1).split("/"), test.value);
    const rows = value.vortexKindExtra.map((row: { id: string; name: string }) =>
      ({ id: row.id, name: row.name, category: "vortex-kind" }));
    const computedId = "catalog-" + createHash("sha256").update(JSON.stringify(rows)).digest("hex").slice(0, 16);
    const { childId, target } = value.catalog;
    const valid = childId === computedId && target.artifactId === computedId
      && target.dialect.artifactKind === "s.stdio.semio" && target.dialect.standard === "v1" && target.dialect.subset === "kit";
    assert.equal(valid, test.accepted, test.id);
  }
  assert.equal(decoded.catalog.childId, closureCases.catalogId);
  assert.deepEqual(Buffer.from(unzipSync(archived)[zipEntry]), authored);
  assert.deepEqual(Buffer.from(unzipSync(trailingZip)[zipEntry]), authored);
  for (const { text, zip } of rejectedDocuments) {
    assert.deepEqual(Buffer.from(unzipSync(zip)[zipEntry]), text);
  }
  const reopened = Buffer.from(unzipSync(validZip)[zipEntry]);
  assert.deepEqual(reopened, zippedSnapshot);
  assert.equal(JSON.parse(reopened.toString("utf8")).representations[1].meshUrl, alternate.url);
  assert.equal((await block3dSnapshotFromJsonText(reopened.toString("utf8"))).meta.description, zipped.meta.description);
  const positionWords = JSON.parse(authored.toString("utf8")).vortices[0].position;
  assert.deepEqual(positionWords.map(({ bits }: { bits: string }) => Buffer.from(bits, "hex").readDoubleBE()), fixture.expected.point);
  for (const mesh of [primary, alternate]) {
    const report = await validator.validateBytes(binary(mesh.url));
    assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  }
  console.log("Native JSON fixture contains the metadata row, an embedded GLB, and the positioned anchor; second file is a valid independent GLB");
} else if (process.env.SEMIO_PUZZLE3D_PORTABLE_CONSUMER_ONLY === "1") {
  const origin = local(process.argv[2] ?? "");
  const browser = await chromium.launch({ channel: process.argv[3] });
  try {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
    const page = await context.newPage();
    const witness = await independentPortableCatalog();
    await verifyPuzzle(page, origin, witness.valid, witness.carrier, witness.misplaced);
  } finally {
    await browser.close();
  }
} else {
  const origin = local(process.argv[2] ?? "");
  const browser = await chromium.launch({ channel: process.argv[3] });
  try {
    const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
    const page = await context.newPage();
    await installImportLogpoints(page, origin);
    const errors: string[] = [];
    context.on("page", child => child.on("pageerror", error => errors.push(error.message)));
    page.on("pageerror", error => errors.push(error.message));
    const notices: string[] = [];
    page.on("console", event => {
      if (event.text().startsWith("catalog-file-status ")) notices.push(event.text());
      if (event.type() === "error" || /^(catalog-file-(status|timeline) |\[os-shell\])/.test(event.text())) console.info(event.text().slice(0, 500));
    });
    await page.addInitScript(() => document.addEventListener("DOMContentLoaded", () => {
      let previous = "";
      const emit = (kind: string, detail: unknown) =>
        console.info("catalog-file-timeline " + JSON.stringify({ ms: Math.round(performance.now()), kind, detail }));
      const observer = new MutationObserver(records => {
        for (const record of records) {
          if (record.attributeName === "data-meshes-json") {
            const meshes = (record.target as Element).getAttribute("data-meshes-json");
            emit("mesh-attribute", { characters: meshes?.length ?? 0 });
          }
        }
        const notices = Array.from(document.querySelectorAll('[data-semio-transient-notice], [role="alert"]'),
          node => node.textContent?.trim().slice(0, 500)).filter(Boolean);
        const switches = Array.from(document.querySelectorAll("[data-semio-document-switch]"),
          node => [node.getAttribute("data-semio-document-switch"), node.textContent?.trim().slice(0, 120)]);
        const loads = Array.from(document.querySelectorAll("[data-semio-document-load-state]"),
          node => ["instance", "operation", "state"].map(field => node.getAttribute("data-semio-document-load-" + field)));
        const state = JSON.stringify({ notices, switches, loads });
        if (state === previous) return;
        previous = state;
        for (const message of notices) console.info("catalog-file-status " + message);
        emit("dom-state", { notices, switches, loads });
      });
      observer.observe(document.body, {
        childList: true, subtree: true, characterData: true,
        attributeFilter: ["data-meshes-json", "data-semio-document-switch", "data-semio-document-load-state"],
      });
    }));
    const world = await mount(page, new URL("/block3d/", origin), blockWorld);
    const meshOnly = process.env.SEMIO_PUZZLE3D_BASELINE_MESH_ONLY === "1";
    if (meshOnly) {
      await pick(page, world, { name: "Primary.glb", mimeType: "model/gltf-binary", buffer: binary(primary.url) });
    } else {
      const originalMeshes = await world.getAttribute("data-meshes-json");
      await pick(page, world, { name: "bad-crc.block3d.zip", mimeType: "application/zip", buffer: corruptZip });
      await refusedZip(page, "bad-crc.block3d.zip");
      assert.equal(await world.getAttribute("data-meshes-json"), originalMeshes);
      console.log("Block3D refused the ZIP with a wrong checksum and preserved the original preview");
      await pick(page, world, { name: "authored.block3d.zip", mimeType: "application/zip", buffer: validZip });
      await seeMesh(page, alternate.url);
      assert.ok(!notices.some(message => message.includes("“authored.block3d.zip” could not be opened as a document.")));
      assert.ok(!notices.some(message => message.includes("“bad-crc.block3d.zip” could not be opened as a document.")));
      const before = await world.getAttribute("data-meshes-json");
      await pick(page, world, { name: "trailing.block3d.zip", mimeType: "application/zip", buffer: trailingZip });
      await refusedZip(page, "trailing.block3d.zip");
      assert.equal(await world.getAttribute("data-meshes-json"), before);
      console.log("Block3D opened the exact deflated ZIP and preserved its preview when the next ZIP member had trailing bytes");
      for (const { id, zip } of rejectedDocuments) {
        const name = `${id}.block3d.zip`;
        await pick(page, world, { name, mimeType: "application/zip", buffer: zip });
        await refusedZip(page, name);
        assert.equal(await world.getAttribute("data-meshes-json"), before, id);
      }

      await pick(page, world, { name: "authored.block3d.json", mimeType: "application/json", buffer: authored });
    }
    await seeMesh(page, primary.url);
    console.log(meshOnly ? "Block3D picked the first GLB through the native mesh chooser" : "Block3D opened the authored native JSON and projected its embedded GLB");
    await pick(page, world, { name: "Alternative.glb", mimeType: "model/gltf-binary", buffer: binary(alternate.url) });
    await seeMesh(page, alternate.url);
    console.log("Block3D picked the second GLB through the native mesh chooser");
    if (!meshOnly) {
      const wrong = JSON.parse(authored.toString("utf8"));
      const previous = await world.getAttribute("data-instances-json");
      wrong.catalog.target.artifactId = "catalog-4f53cda18c2baa0c";
      await pick(page, world, { name: "wrong-catalog.block3d.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(wrong)) });
      await page.locator("[data-semio-transient-notice]").filter({ hasText: "Use a Block 3D file whose catalog reference matches its vortex kinds." })
        .waitFor({ state: "visible", timeout: 15_000 });
      assert.equal(await world.getAttribute("data-instances-json"), previous);
      await seeMesh(page, alternate.url);
    }
    const file = await downloadCatalog(page, world);
    if (meshOnly) {
      throw new Error("The baseline only verifies the mesh picker. Run the full catalog scenario without SEMIO_PUZZLE3D_BASELINE_MESH_ONLY.");
    }
    const { name, buffer } = file;
    assert.equal(name, fixture.download.filename);
    assert.ok(buffer.length <= fixture.download.maximumBytes);
    const exported = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(buffer));
    assert.equal(exported.schema, "manifest");
    assert.equal(exported.objectKinds.length, 1);
    const [kind] = exported.objectKinds;
    assert.equal(kind.id, source.objectKind.id);
    assert.equal(kind.label, source.objectKind.label);
    assert.equal(kind.description, source.objectKind.description);
  if (process.env.SEMIO_EXPECT_PUZZLE3D_PORTABLE_CATALOG === "1") {
    assert.equal(exported.kindCompatibility[0].id, fixture.source.compatibility[0].id);
  }
    assert.deepEqual(kind.vortices[0], fixture.wire.objectKinds[0].vortices[0]);
    assert.deepEqual(kind.representations.slice(0, 2), fixture.wire.objectKinds[0].representations.slice(0, 2));
    assert.equal(kind.representations.length, 3);
    assert.equal(kind.representations[2].name, "Alternative");
    assert.equal(kind.representations[2].url, alternate.url);
    const puzzle = process.env.SEMIO_PUZZLE3D_CATALOG_CONSUMER;
    if (puzzle) {
      const consumer = local(puzzle);
      assert.notEqual(consumer.origin, origin.origin, "The Puzzle handoff must exercise another origin");
      await verifyPuzzle(await context.newPage(), consumer, file);
      await pick(page, world, { name: "shared-asset.block3d.json", mimeType: "application/json", buffer: sharedAuthored });
      await seeMesh(page, sharedMesh.meshUrl);
      await verifyMeshTransport(page, origin);
      const sharedFile = await downloadCatalog(page, world);
      const shared = JSON.parse(sharedFile.buffer.toString("utf8")).objectKinds[0];
      assert.equal(shared.id, sharedMesh.id);
      assert.equal(shared.representations[1].url, sharedMesh.meshUrl);
      await verifyPuzzle(await context.newPage(), consumer, sharedFile, { label: sharedMesh.name, url: sharedMesh.meshUrl });
    }
    if (process.env.SEMIO_EXPECT_PUZZLE3D_PORTABLE_CATALOG === "1") {
      await verifyPortableCatalog(page, world, puzzle ? local(puzzle) : undefined);
    }
    assert.deepEqual(errors, []);
    console.log(`Block3D downloaded the complete catalog at ${buffer.length} bytes, including both GLBs and the authored anchor`);
  } finally {
    await browser.close();
  }
}
