import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, open, realpath, writeFile } from "node:fs/promises";
import { basename, dirname, join, relative, resolve, sep } from "node:path";

const schema = "semio.bim.pages-acceptance-bundle/v1";
const evidenceKinds = ["browser", "visual", "speed", "upgrade"];
const sha256Pattern = /^[a-f0-9]{64}$/u;

const digest = bytes => createHash("sha256").update(bytes).digest("hex");

async function readPhysical(path, label, signal) {
  signal?.throwIfAborted();
  const physical = await lstat(path);
  if (!physical.isFile() || physical.isSymbolicLink()) throw new Error(`Expected a physical file for ${label}`);
  const file = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  try {
    const current = await file.stat();
    if (!current.isFile() || physical.dev !== current.dev || physical.ino !== current.ino) throw new Error(`${label} was replaced before reading`);
    const bytes = await file.readFile({ signal });
    signal?.throwIfAborted();
    return bytes;
  } finally { await file.close(); }
}

async function readPinned(path, pin, label, signal) {
  const bytes = await readPhysical(path, label, signal);
  if (digest(bytes) !== pin) throw new Error(`${label} digest differs from its pin`);
  return bytes;
}

function evidencePathParts(path) {
  if (typeof path !== "string" || !path.endsWith(".json")) throw new Error("Invalid Pages evidence path");
  const parts = path.split("/");
  if (parts.some(part => !/^[a-zA-Z0-9_-][a-zA-Z0-9_.-]*$/u.test(part))) throw new Error("Invalid Pages evidence path");
  return parts;
}


async function physicalEvidencePath(root, parts, signal) {
  let parent = root;
  for (const part of parts.slice(0, -1)) {
    signal?.throwIfAborted();
    parent = join(parent, part);
    const segment = await lstat(parent);
    if (!segment.isDirectory() || segment.isSymbolicLink()) throw new Error("Pages evidence path must use physical directories");
  }
  if (await realpath(parent) !== parent) throw new Error("Pages evidence path must stay in the bundle directory");
  return join(parent, parts.at(-1));
}

/** 📚 Reads the exact four evidence records beneath a pinned local release bundle. */
export async function readPagesAcceptanceBundleV1(indexPath, indexSha256, signal) {
  if (typeof indexSha256 !== "string" || !sha256Pattern.test(indexSha256)) throw new Error("Expected a Pages evidence bundle digest");
  signal?.throwIfAborted();
  const index = resolve(indexPath), root = await realpath(dirname(index));
  const indexBytes = await readPinned(join(root, basename(index)), indexSha256, "Pages evidence bundle", signal);
  const bundle = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(indexBytes));
  if (bundle?.schema !== schema || Object.keys(bundle).length !== 2 || !bundle.records
    || Object.keys(bundle.records).length !== evidenceKinds.length || !evidenceKinds.every(kind => Object.hasOwn(bundle.records, kind))) {
    throw new Error("Unexpected Pages evidence bundle schema");
  }
  const normalized = new Set([basename(index).toLowerCase()]);
  const rows = evidenceKinds.map(kind => {
    const row = bundle.records[kind];
    if (!row || typeof row.sha256 !== "string" || !sha256Pattern.test(row.sha256) || Object.keys(row).length !== 2) throw new Error(`Invalid Pages ${kind} evidence record`);
    const parts = evidencePathParts(row.path);
    const folded = row.path.toLowerCase();
    if (normalized.has(folded)) throw new Error("Pages requires distinct evidence records");
    normalized.add(folded);
    return { kind, parts, sha256: row.sha256 };
  });
  const records = {};
  for (const { kind, parts, sha256 } of rows) {
    signal?.throwIfAborted();
    const path = await physicalEvidencePath(root, parts, signal);
    const bytes = await readPinned(path, sha256, `Pages ${kind} evidence`, signal);
    records[kind] = { path, sha256, bytes };
  }
  return { indexSha256, records: /** @type {Record<"browser" | "visual" | "speed" | "upgrade", { path: string, sha256: string, bytes: Buffer }>} */ (records) };
}

/** 📦 Writes a new index over the actual four local proof files after hashing each. */
export async function assemblePagesAcceptanceBundleV1(indexPath, inputs, signal) {
  signal?.throwIfAborted();
  const index = resolve(indexPath), lexicalRoot = dirname(index), root = await realpath(lexicalRoot);
  const normalized = new Set([basename(index).toLowerCase()]);
  const rows = evidenceKinds.map(kind => {
    const path = relative(lexicalRoot, resolve(inputs[kind])).split(sep).join("/");
    const parts = evidencePathParts(path);
    if (normalized.has(path.toLowerCase())) throw new Error("Pages requires distinct evidence records");
    normalized.add(path.toLowerCase());
    return { kind, path, parts };
  });
  const records = {};
  for (const {kind, path, parts} of rows) {
    const physical = await physicalEvidencePath(root, parts, signal);
    const bytes = await readPhysical(physical, `Pages ${kind} evidence`, signal);
    records[kind] = { path, sha256: digest(bytes) };
  }
  const bytes = Buffer.from(JSON.stringify({ schema, records }, null, 2) + "\n");
  signal?.throwIfAborted();
  const target = join(root,basename(index));
  await writeFile(target, bytes, { flag: "wx" });
  return { path: target, indexSha256: digest(bytes) };
}

if (import.meta.main) {
  const [index, browser, visual, speed, upgrade, extra] = process.argv.slice(2);
  if (!index || !browser || !visual || !speed || !upgrade || extra) throw new Error("Usage: bim-pages-acceptance-bundle.mjs INDEX BROWSER_PROOF VISUAL_VERDICT SPEED_PROOF UPGRADE_PROOF");
  const controller = new AbortController();
  const cancel = () => controller.abort(new Error("Assembly cancelled"));
  process.once("SIGINT",cancel);
  process.once("SIGTERM",cancel);
  try {
    console.log(JSON.stringify(await assemblePagesAcceptanceBundleV1(index, { browser, visual, speed, upgrade }, controller.signal)));
  } finally {
    process.off("SIGINT",cancel);
    process.off("SIGTERM",cancel);
  }
}
