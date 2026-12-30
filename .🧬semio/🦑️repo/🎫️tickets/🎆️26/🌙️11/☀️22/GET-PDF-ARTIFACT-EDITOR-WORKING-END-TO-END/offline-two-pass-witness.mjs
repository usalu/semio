import { createHash } from "node:crypto";
import { prepareReleaseAuthority } from "./offline-release-authority.mjs";
import { makeVersionEnvelope } from "./offline-version-routes.mjs";

const encoder = new TextEncoder();
const sha = value => createHash("sha256").update(value).digest("hex");
const digest = value => typeof value === "string" && /^[a-f0-9]{64}$/u.test(value);
const encode = value => encoder.encode(value);
const same = (left, right) => JSON.stringify(left) === JSON.stringify(right);
const reserved = "__semio_release__/";
const rootWorker = "semio-origin-worker.js";

/** 🧬️ Models snapshotSite's ordered file-row seal for an immutable in-memory tree. */
export function sealRows(files, captureSha256) {
  if (!digest(captureSha256) || !(files instanceof Map) || !files.has("index.html")) throw new Error("invalid tree or capture");
  const rows = [...files].map(([path, value]) => {
    if (typeof path !== "string" || path !== path.normalize("NFC") || path.startsWith("/") || path.split("/").some(part => !part || part === "." || part === "..") || /[\\\u0000-\u001f]/u.test(path) || !(value instanceof Uint8Array)) throw new Error("invalid tree member");
    return [path, value.length, sha(value)];
  }).sort((a,b) => Buffer.compare(Buffer.from(a[0]), Buffer.from(b[0])));
  return { schema: "semio.pdf.pages-static-site/v1", captureSha256, sha256: sha(JSON.stringify(rows)), files: rows.length, bytes: rows.reduce((sum,row) => sum + row[1], 0) };
}

/** 🧾️ Requires each release inventory asset to equal the immutable base tree. */
function validateInventoryBase(inventory, baseFiles, baseSeal) {
  if (inventory?.siteSha256 !== baseSeal.sha256 || inventory.captureSha256 !== baseSeal.captureSha256 || !Array.isArray(inventory.assets)) throw new Error("inventory base seal mismatch");
  for (const asset of inventory.assets) {
    const path = asset.url === "/" ? "index.html" : asset.url.slice(1).split("/").map(decodeURIComponent).join("/");
    const body = baseFiles.get(path);
    if (!body || body.length !== asset.length || sha(body) !== asset.sha256) throw new Error("inventory member differs from base");
  }
}

/** 🏗️ Generates a separate, deliberately inert worker graph for a deterministic packaging witness. */
function buildWorker(head, generation, revision) {
  const child = reserved + generation + "/worker.js";
  const root = "import { start } from " + JSON.stringify("./" + child) + ";\nstart(Object.freeze(" + JSON.stringify(head) + "));\n";
  const implementation = "export const witnessRevision = " + JSON.stringify(revision) + ";\nexport function start(head) { return head; }\n";
  return new Map([[rootWorker, encode(root)], [child, encode(implementation)]]);
}

/** 📦️ Constructs the independent base, authority, worker graph and final combined seals. */
export async function makeTwoPassWitness(input) {
  const { baseFiles, token, origin, workerRevision } = input, expectedBaseSeal = structuredClone(input.expectedBaseSeal), inventory = structuredClone(input.inventory);
  if (typeof workerRevision !== "string" || !/^[a-zA-Z0-9_-]{1,16}$/u.test(workerRevision)) throw new Error("invalid worker revision");
  const baseSeal = sealRows(baseFiles, expectedBaseSeal.captureSha256);
  if (!same(baseSeal, expectedBaseSeal)) throw new Error("base seal changed");
  for (const [path, body] of baseFiles) {
    if (path === rootWorker || path.startsWith(reserved)) throw new Error("bootstrap namespace collision");
    if (Buffer.from(body).includes(reserved) || Buffer.from(body).includes(rootWorker)) throw new Error("base references bootstrap namespace");
  }
  validateInventoryBase(inventory, baseFiles, baseSeal);
  const version = await makeVersionEnvelope(inventory, token), inventoryBytes = encode(JSON.stringify(inventory)), versionBytes = encode(JSON.stringify(version));
  const head = { schema: "semio.pdf.static-release-trust/v1", origin, inventorySha256: sha(inventoryBytes), generation: inventory.generation, siteSha256: baseSeal.sha256, captureSha256: baseSeal.captureSha256, componentSha256: inventory.componentSha256, token, versionEnvelopeGeneration: version.generation };
  await prepareReleaseAuthority({ trustedBootstrapTuple: head, origin, inventoryBytes });
  const graph = buildWorker(head, inventory.generation, workerRevision);
  const bootstrap = new Map([...graph, [reserved + inventory.generation + "/inventory.json", inventoryBytes], [reserved + inventory.generation + "/version.json", versionBytes]]);
  const graphReceipt = [...graph].map(([path, value]) => ({ path, length: value.length, sha256: sha(value) })).sort((a,b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  if (!same(sealRows(baseFiles, expectedBaseSeal.captureSha256), expectedBaseSeal) || !same(input.inventory, inventory)) throw new Error("base or inventory changed during build");
  const finalFiles = new Map(baseFiles);
  for (const [path, body] of bootstrap) { if (finalFiles.has(path)) throw new Error("bootstrap collision"); finalFiles.set(path, body); }
  return { baseSeal, inventory: structuredClone(inventory), version, head, graphReceipt, bootstrap, finalSeal: sealRows(finalFiles, baseSeal.captureSha256) };
}

/** 🔍️ Verifies the independently retained base, authority, worker receipt and final seal. */
export async function verifyTwoPassWitness({ baseFiles, witness, expected }) {
  if (!same(sealRows(baseFiles, expected.baseSeal.captureSha256), expected.baseSeal) || !same(witness.baseSeal, expected.baseSeal)) throw new Error("base boundary mismatch");
  if (!same(witness.head, expected.head) || !same(witness.inventory, expected.inventory) || !same(witness.version, expected.version)) throw new Error("authority boundary mismatch");
  validateInventoryBase(witness.inventory, baseFiles, expected.baseSeal);
  const generation = witness.inventory.generation, prefix = reserved + generation + "/", worker = prefix + "worker.js";
  const names = [rootWorker, worker, prefix + "inventory.json", prefix + "version.json"].sort();
  if (!(witness.bootstrap instanceof Map) || !same([...witness.bootstrap.keys()].sort(), names)) throw new Error("bootstrap inventory mismatch");
  const inventoryBytes = witness.bootstrap.get(prefix + "inventory.json"), versionBytes = witness.bootstrap.get(prefix + "version.json");
  if (sha(inventoryBytes) !== witness.head.inventorySha256 || new TextDecoder().decode(inventoryBytes) !== JSON.stringify(witness.inventory) || new TextDecoder().decode(versionBytes) !== JSON.stringify(witness.version)) throw new Error("bootstrap bytes mismatch");
  await prepareReleaseAuthority({ trustedBootstrapTuple: expected.head, origin: expected.head.origin, inventoryBytes });
  const graph = [rootWorker, worker].map(path => { const body = witness.bootstrap.get(path); return { path, length: body.length, sha256: sha(body) }; }).sort((a,b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  if (!same(graph, expected.graphReceipt) || !same(witness.graphReceipt, expected.graphReceipt)) throw new Error("worker graph mismatch");
  const finalFiles = new Map(baseFiles);
  for (const [path, body] of witness.bootstrap) { if (finalFiles.has(path)) throw new Error("bootstrap collision"); finalFiles.set(path, body); }
  const finalSeal = sealRows(finalFiles, expected.baseSeal.captureSha256);
  if (!same(finalSeal, expected.finalSeal) || !same(witness.finalSeal, expected.finalSeal)) throw new Error("final boundary mismatch");
  return finalSeal;
}
