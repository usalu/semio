import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, open, realpath, unlink } from "node:fs/promises";
import { basename, dirname, join, relative, resolve, sep } from "node:path";

const schema = "semio.bim.pages-acceptance-bundle/v1";
const evidenceKinds = ["browser", "visual", "speed", "upgrade"];
const sha256Pattern = /^[a-f0-9]{64}$/u;

const digest = bytes => createHash("sha256").update(bytes).digest("hex");

const MAX_INDEX_BYTES = 64 * 1024;
const MAX_RECORD_BYTES = Object.freeze({browser:256*1024,visual:4*1024*1024,speed:64*1024,upgrade:2*1024*1024});

async function readPhysical(path, label, maximum, signal) {
  signal?.throwIfAborted();
  const before = await lstat(path,{bigint:true});
  if (!before.isFile() || before.isSymbolicLink()) throw new Error(`Expected a physical file for ${label}`);
  if (before.size <= 0n || before.size > BigInt(maximum)) throw new Error(`Expected bounded ${label} bytes`);
  const same = (a,b) => a.dev===b.dev && a.ino===b.ino && a.mode===b.mode && a.size===b.size && a.mtimeNs===b.mtimeNs && a.ctimeNs===b.ctimeNs;
  const file = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0) | (constants.O_NONBLOCK ?? 0));
  try {
    const opened = await file.stat({bigint:true});
    if (!opened.isFile() || !same(before,opened)) throw new Error(`${label} was replaced before reading`);
    const buffer=Buffer.alloc(Number(before.size)+1);let offset=0;
    while(offset<buffer.length){signal?.throwIfAborted();const result=await file.read(buffer,offset,buffer.length-offset,offset);if(!result.bytesRead)break;offset+=result.bytesRead;}
    const after=await file.stat({bigint:true}),named=await lstat(path,{bigint:true});
    if(offset!==Number(before.size)||!same(before,after)||!same(before,named)||await realpath(path)!==path)throw new Error(`${label} changed during reading`);
    signal?.throwIfAborted();return buffer.subarray(0,offset);
  } finally { await file.close(); }
}

async function readPinned(path, pin, label, maximum, signal) {
  const bytes = await readPhysical(path, label, maximum, signal);
  if (digest(bytes) !== pin) throw new Error(`${label} digest differs from its pin`);
  return bytes;
}

/** 🗂️ Reads one physical proof under the same byte limit as the final Pages bundle. */
export async function readPagesAcceptanceRecordV1(path, kind, signal) {
  if (!Object.hasOwn(MAX_RECORD_BYTES, kind) || resolve(path) !== path) throw new Error("Expected an absolute Pages evidence record path and kind");
  return readPhysical(path, `Pages ${kind} evidence`, MAX_RECORD_BYTES[kind], signal);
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
  const indexBytes = await readPinned(join(root, basename(index)), indexSha256, "Pages evidence bundle", MAX_INDEX_BYTES, signal);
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
    const bytes = await readPinned(path, sha256, `Pages ${kind} evidence`, MAX_RECORD_BYTES[kind], signal);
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
    const bytes = await readPagesAcceptanceRecordV1(physical, kind, signal);
    records[kind] = { path, sha256: digest(bytes) };
  }
  const bytes = Buffer.from(JSON.stringify({ schema, records }, null, 2) + "\n");
  signal?.throwIfAborted();
  if(bytes.length>MAX_INDEX_BYTES)throw new Error("Expected bounded Pages evidence bundle bytes");
  const target = join(root,basename(index));
  const file=await open(target,constants.O_WRONLY|constants.O_CREAT|constants.O_EXCL|(constants.O_NOFOLLOW??0),0o600);
  const identity=await file.stat({bigint:true});let complete=false;
  try {await file.writeFile(bytes,{signal});signal?.throwIfAborted();complete=true;}
  finally {
    await file.close();
    if(!complete){const named=await lstat(target,{bigint:true}).catch(error=>{if(error.code==="ENOENT")return undefined;throw error;});if(named&&named.dev===identity.dev&&named.ino===identity.ino)await unlink(target);}
  }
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
