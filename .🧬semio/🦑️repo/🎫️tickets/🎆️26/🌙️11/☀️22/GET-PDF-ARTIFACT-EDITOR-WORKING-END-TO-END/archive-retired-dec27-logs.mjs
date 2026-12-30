import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {createReadStream, createWriteStream} from "node:fs";
import {link, lstat, mkdtemp, readdir, rm, unlink} from "node:fs/promises";
import {join, relative} from "node:path";
import {Transform, Writable} from "node:stream";
import {pipeline} from "node:stream/promises";
import {createGunzip, createGzip} from "node:zlib";

const cutoff = BigInt(Date.parse("2026-12-27T02:00:00Z")) * 1_000_000n;
const root = join(import.meta.dirname, "🗑️generated");
const owner = await lstat(root, {bigint: true});
if (!owner.isDirectory() || owner.isSymbolicLink()) throw Error("The generated log owner must be a physical directory");

function closed(path) {
  const result = spawnSync("lsof", ["-nP", path]);
  return result.status === 1 && !result.stdout?.length && !result.stderr?.length;
}

async function *logs(directory) {
  for (const entry of await readdir(directory, {withFileTypes: true})) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) yield* logs(path);
    else if (entry.isFile() && /[.]log(?:[.]err)?$/u.test(entry.name)) yield path;
  }
}

const selected = [];
for await (const path of logs(root)) {
  const meta = await lstat(path, {bigint: true});
  if (Buffer.byteLength(path + ".gz") <= 256 && (path + ".gz").length <= 256 &&
      meta.isFile() && meta.nlink === 1n && meta.dev === owner.dev &&
      meta.mtimeNs < cutoff && meta.size >= 262144n) selected.push([path, meta]);
}
if (process.argv[2] === "--plan") {
  console.log(JSON.stringify({entries: selected.length, allocated: selected.reduce((total, [,meta]) => total + Number(meta.blocks) * 512, 0)}));
  process.exit(0);
}
if (process.argv.length !== 2) throw Error("Unexpected archive option");
const scratch = await mkdtemp(join(root, "retired-log-compress-"));
try {
  for (const [path, original] of selected) {
    if (!closed(path)) continue;
    const candidate = join(scratch, "candidate.gz"), archive = path + ".gz";
    const sourceHash = createHash("sha256"), restoredHash = createHash("sha256");
    await pipeline(createReadStream(path), new Transform({
      transform(chunk, _encoding, done) { sourceHash.update(chunk); done(null, chunk); },
    }), createGzip({level: 4}), createWriteStream(candidate, {flags: "wx", mode: 0o600}));
    await pipeline(createReadStream(candidate), createGunzip(), new Writable({
      write(chunk, _encoding, done) { restoredHash.update(chunk); done(); },
    }));
    const digest = sourceHash.digest("hex");
    if (restoredHash.digest("hex") !== digest) throw Error("The gzip did not restore " + relative(root, path));
    try { await link(candidate, archive); }
    catch (error) {
      if (error.code !== "EEXIST") throw error;
      await unlink(candidate);
      continue;
    }
    const current = await lstat(path, {bigint: true});
    if (["ino", "dev", "nlink", "size", "mtimeNs", "ctimeNs"].some(field => current[field] !== original[field]) || !closed(path)) {
      throw Error("The source log changed before retirement: " + relative(root, path));
    }
    const compressed = await lstat(archive, {bigint: true});
    await unlink(path);
    await unlink(candidate);
    console.log(JSON.stringify({path: relative(root, path), sha256: digest, bytes: Number(original.size),
      allocatedBefore: Number(original.blocks) * 512, allocatedAfter: Number(compressed.blocks) * 512}));
  }
} finally {
  await rm(scratch, {recursive: true, force: true});
}
