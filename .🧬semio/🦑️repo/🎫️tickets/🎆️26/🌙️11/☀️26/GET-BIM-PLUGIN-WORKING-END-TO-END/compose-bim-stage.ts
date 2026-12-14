import { stagePayload } from "./bim-stage-payload.ts";
import { createHash } from "node:crypto";
import { closeSync, constants, copyFileSync, existsSync, lstatSync, mkdirSync, openSync, readFileSync, readSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { isAbsolute, join } from "node:path";

type Update = [path: string, live: string | null, predecessor: string | null, next: string];
type Row = [path: string, live: string | null, next: string, owner: string];
const [baseStage, successor, expectedInventory, ...updates] = Bun.argv.slice(2);
if (!baseStage || !successor || !expectedInventory || updates.length === 0) throw Error("Expected base stage, successor, base inventory SHA-256, and patch stages");
for (const stage of [baseStage, successor, ...updates]) if (!/^[a-z][a-z0-9-]*$/.test(stage)) throw Error("Bad stage name: " + stage);
const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, baseStage);
const target = join(generated, successor);
const pending = target + ".pending";
if (existsSync(target) || existsSync(pending)) throw Error("Successor already exists");

const digestBuffer = Buffer.alloc(64 * 1024);
const baseBytes = readFileSync(join(source, "inventory.json"));
if (digest(baseBytes) !== expectedInventory) throw Error("Source stage inventory changed");
const baseRows: Row[] = JSON.parse(baseBytes.toString("utf8"));
const meta = JSON.parse(readFileSync(join(source, "stage.json"), "utf8"));
if (meta.id !== baseStage || meta.deletes.length !== 0 || Object.keys(meta.bases).length !== baseRows.length) throw Error("Wrong base stage");
const entries = new Map<string, { row: Row; file: string }>();
for (const row of baseRows) {
  const [path, live, output] = row;
  relative(path);
  if (entries.has(path) || meta.bases[path] !== live) throw Error("Base inventory mismatch: " + path);
  checkLive(path, live);
  const file = stagePayload(source, path, output);
  verify(file, output);
  entries.set(path, { row, file });
}
let applied = 0;
for (const stage of updates) {
  const patch = join(generated, stage);
  const rows: Update[] = JSON.parse(readFileSync(join(patch, "updates.json"), "utf8"));
  const seen = new Set<string>();
  for (const [path, live, old, next] of rows) {
    relative(path);
    if (seen.has(path)) throw Error("Repeated patch entry: " + path);
    seen.add(path);
    const previous = entries.get(path);
    if ((previous ? previous.row[1] : live) !== live || (previous ? previous.row[2] : live) !== old) throw Error("Patch predecessor mismatch: " + path);
    checkLive(path, live);
    const file = stagePayload(patch, path, next);
    verify(file, next);
    entries.set(path, { row: [path, live, next, stage], file });
    applied++;
  }
}

const rows = [...entries.values()].map(({ row }) => row);
const inventory = JSON.stringify(rows) + "\n";
mkdirSync(pending);
try {
  mkdirSync(join(pending, "base"));
  mkdirSync(join(pending, "objects"));
  for (const [path, { row, file }] of entries) {
    checkLive(path, row[1]);
    const destination = stagePayload(pending, path, row[2]);
    if (!existsSync(destination)) copyFileSync(file, destination, constants.COPYFILE_EXCL | constants.COPYFILE_FICLONE);
    verify(destination, row[2]);
  }
  writeFileSync(join(pending, "inventory.json"), inventory);
  writeFileSync(join(pending, "stage.json"), JSON.stringify({ ...meta, id: successor, bases: Object.fromEntries(rows.map(([path, live]) => [path, live])) }, null, 2) + "\n");
  renameSync(pending, target);
} catch (error) {
  rmSync(pending, { recursive: true, force: true });
  throw error;
}
console.log(JSON.stringify({ paths: rows.length, applied, inventorySha256: digest(inventory) }));

function relative(path: string) {
  if (path.length > 256 || isAbsolute(path) || path.includes("\\") || path.split("/").some(part => part === "" || part === "." || part === "..")) {
    throw Error("Invalid stage path: " + path);
  }
}

function digest(value: string | Buffer) {
  return createHash("sha256").update(value).digest("hex");
}

function verify(file: string, expected: string) {
  if (!lstatSync(file).isFile()) throw Error("Stage input is not a regular file: " + file);
  const fd = openSync(file, "r");
  try {
    const hash = createHash("sha256");
    for (;;) {
      const read = readSync(fd, digestBuffer, 0, digestBuffer.length, null);
      if (read === 0) break;
      hash.update(digestBuffer.subarray(0, read));
    }
    if (hash.digest("hex") !== expected) throw Error("Source changed: " + file);
  } finally {
    closeSync(fd);
  }
}

function checkLive(path: string, expected: string | null) {
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (expected === null) {
    if (stat) throw Error("New path already exists: " + path);
  } else {
    if (!stat?.isFile()) throw Error("Live path is missing or not a file: " + path);
    verify(path, expected);
  }
}
