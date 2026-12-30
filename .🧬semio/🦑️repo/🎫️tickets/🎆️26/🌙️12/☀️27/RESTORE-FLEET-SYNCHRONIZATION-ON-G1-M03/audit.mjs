import { constants } from "node:fs";
import { copyFile, mkdir, open, readdir, readFile, stat, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { inflateSync } from "node:zlib";

const [needle, ...roots] = process.argv.slice(2);
if (needle === "--replica") {
  const directory = ".cache/f";
  const files = await readdir(directory, { withFileTypes: true });
  console.log(files.filter(entry => entry.isFile()).map(entry => entry.name).sort().join("\n"));
  for (const name of ["boot/beat.json", "boot/rebaseline.json", "boot/content-compare.json", "replica-status.json", "converge.json", "publish-pending.json", "health.json", "verify-request.json"]) {
    try {
      const state = JSON.parse(await readFile(join(directory, name), "utf8"));
      const value = name === "health.json" ? { store: state.store, failures: state.failures, pending: state.pending, findings: state.findings?.map(({ kind, count }) => ({ kind, count })) } : state;
      console.log(name, JSON.stringify(value).slice(0, 4000));
    } catch (error) {
      if (error.code !== "ENOENT" && !(error instanceof SyntaxError)) throw error;
    }
  }
  const { storeRoot, originId } = JSON.parse(await readFile(join(directory, "machine.json"), "utf8"));
  const origin = join(storeRoot, "v1", "origins", originId);
  for (const name of ["ready.json", "sidecar-code.json", "sidecars.json"]) {
    try {
      const state = JSON.parse(await readFile(join(origin, name), "utf8"));
      const { stage, ready, updatedMs, refusal, reason, fault, tail } = state;
      const summary = name === "ready.json" ? { state: state.state, stage, ready, updatedMs, refusal, reason, fault, tail: tail?.slice(-3), heldStages: state.heldStages } : state;
      console.log(name, JSON.stringify(summary).slice(0, 1600));
    } catch (error) {
      if (error.code !== "ENOENT" && !(error instanceof SyntaxError)) throw error;
    }
  }
  for (const name of ["tmp", "boot"]) {
    try {
      const entries = await readdir(join(directory, name), { withFileTypes: true });
      const sizes = [];
      for (const entry of entries.filter(entry => entry.isFile())) {
        try {
          const info = await stat(join(directory, name, entry.name));
          sizes.push({ name: entry.name, bytes: info.size, modified: info.mtimeMs });
        } catch (error) {
          if (error.code !== "ENOENT") throw error;
        }
      }
      console.log(name, sizes.length, JSON.stringify(sizes.sort((a, b) => b.bytes - a.bytes).slice(0, 10)));
    } catch (error) {
      if (error.code !== "ENOENT") throw error;
    }
  }
  process.exit(0);
}
if (needle === "--lines") {
  const [file, start, end] = roots;
  const lines = (await readFile(file, "utf8")).split("\n");
  for (let index = Number(start) - 1; index < Number(end); index++) {
    console.log(`${index + 1}: ${lines[index]}`);
  }
  process.exit(0);
}
if (needle === "--native") {
  const { storeRoot } = JSON.parse(await readFile(".cache/f/machine.json", "utf8"));
  const [target] = roots;
  if (!target) {
    console.log(await readdir(join(storeRoot, "v1", "native")));
    process.exit(0);
  }
  const directory = join(storeRoot, "v1", "native", target);
  for (const entry of (await readdir(directory, { withFileTypes: true })).filter(entry => entry.isDirectory())) {
    const root = join(directory, entry.name);
    try {
      const members = await readdir(root);
      if (!members.includes("native.json")) continue;
      const { sourceDigest, sha256, publishedAtMs, publisher } = JSON.parse(await readFile(join(root, "native.json"), "utf8"));
      console.log(JSON.stringify({ sourceDigest, sha256, publishedAtMs, publisher, promoted: members.includes("promoted.json"), withdrawn: members.includes("withdrawn.json"), release: members.includes("release.json") }));
    } catch (error) {
      if (error.code !== "ENOENT") throw error;
    }
  }
  process.exit(0);
}
if (needle === "--pending") {
  const file = await open(".cache/f/state.ckp");
  try {
    const read = async (position, length) => {
      const buffer = Buffer.alloc(length);
      if ((await file.read(buffer, 0, length, position)).bytesRead !== length) throw new Error("Truncated checkpoint.");
      return buffer;
    };
    const header = await read(0, 96);
    if (header.toString("ascii", 0, 8) !== "SEMIOSNP") throw new Error("Unrecognized checkpoint.");
    const parts = await read(96, header.readUInt32LE(28) * 32);
    const sections = new Map();
    let position = 96 + parts.length;
    for (let offset = 0; offset < parts.length; offset += 32) {
      const name = parts.toString("ascii", offset, offset + 24).split("\0")[0];
      const length = Number(parts.readBigUInt64LE(offset + 24));
      sections.set(name, { position, length });
      position += length;
    }
    const section = async (name, offset, length) => {
      const part = sections.get(name);
      if (!part || offset < 0 || offset + length > part.length) throw new Error(`Invalid section ${name}.`);
      return read(part.position + offset, length);
    };
    const paths = header.readUInt32LE(24);
    const ids = await section("queue.ids", 0, paths * 4);
    const counts = {};
    for (let offset = 0; offset < ids.length; offset += 4) {
      const id = ids.readInt32LE(offset);
      const start = (await section("book.starts", id * 8, 8)).readDoubleLE();
      const length = (await section("book.lengths", id * 2, 2)).readUInt16LE();
      const path = (await section("book.pages", start, length)).toString("utf8");
      const prefix = path.startsWith(".git/") ? path.split("/").slice(0, 2).join("/") : path.split("/")[0];
      counts[prefix] = (counts[prefix] ?? 0) + 1;
    }
    console.log(JSON.stringify({ generation: header.readUInt32LE(12), paths, counts }));
  } finally {
    await file.close();
  }
  process.exit(0);
}
if (needle === "--git") {
  const head = (await readFile(".git/HEAD", "utf8")).trim();
  console.log("HEAD", head);
  if (head.startsWith("ref: ")) console.log("Tip", (await readFile(join(".git", head.slice(5)), "utf8")).trim());
  const packs = await readdir(".git/objects/pack");
  for (const name of packs.filter(name => name.endsWith(".pack"))) {
    console.log("Pack", name, (await stat(join(".git/objects/pack", name))).size);
  }
  console.log("Loose object directories", (await readdir(".git/objects", { withFileTypes: true })).filter(entry => /^[0-9a-f]{2}$/.test(entry.name)).length);
  process.exit(0);
}
if (needle === "--preserve-git") {
  const [backup] = roots;
  await mkdir(backup, { mode: 0o700 });
  const pending = [".git"];
  const disappeared = [];
  let copied = 0;
  while (pending.length > 0) {
    const directory = pending.pop();
    const entries = await readdir(directory, { withFileTypes: true });
    for (const entry of entries) {
      const source = join(directory, entry.name);
      if (entry.isDirectory()) pending.push(source);
      if (!entry.isFile() || entry.name.endsWith(".lock")) continue;
      const target = join(backup, source);
      await mkdir(dirname(target), { recursive: true, mode: 0o700 });
      try {
        await copyFile(source, target, constants.COPYFILE_FICLONE_FORCE | constants.COPYFILE_EXCL);
        copied++;
      } catch (error) {
        if (error.code !== "ENOENT") throw error;
        disappeared.push(source);
      }
    }
  }
  await writeFile(join(backup, "manifest.json"), JSON.stringify({ copied, disappeared }, null, 2));
  console.log("Copied", copied, "Git files.", disappeared.length, "disappeared during the copy.");
  process.exit(0);
}
if (needle === "--check-commits") {
  const [backup, ...commits] = roots;
  const objects = join(backup, ".git", "objects");
  const packs = join(objects, "pack");
  const remaining = new Set(commits);
  for (const hash of commits) {
    if (!/^[0-9a-f]{40}$/.test(hash)) throw new Error("Pass full Git commit IDs.");
    let bytes;
    try {
      bytes = await readFile(join(objects, hash.slice(0, 2), hash.slice(2)));
    } catch (error) {
      if (error.code === "ENOENT") continue;
      throw error;
    }
    const [header, content] = inflateSync(bytes).toString("utf8").split("\0");
    if (!header.startsWith("commit ") || !content.startsWith("tree ")) throw new Error(`Invalid commit ${hash}`);
    console.log(hash, content.split("\n").slice(0, 2).join(" "));
    remaining.delete(hash);
  }
  for (const name of (await readdir(packs)).filter(name => name.endsWith(".idx"))) {
    const data = await readFile(join(packs, name));
    if (data.readUInt32BE(0) !== 0xff744f63 || data.readUInt32BE(4) !== 2) continue;
    for (const hash of remaining) {
      const id = Buffer.from(hash, "hex");
      let start = id[0] === 0 ? 0 : data.readUInt32BE(8 + (id[0] - 1) * 4);
      let end = data.readUInt32BE(8 + id[0] * 4);
      while (start < end) {
        const index = Math.floor((start + end) / 2);
        const offset = 1032 + index * 20;
        const ordering = Buffer.compare(data.subarray(offset, offset + 20), id);
        if (ordering === 0) {
          await stat(join(packs, name.replace(/\.idx$/, ".pack")));
          console.log(hash, "indexed in", name);
          remaining.delete(hash);
          break;
        }
        if (ordering < 0) start = index + 1;
        else end = index;
      }
    }
  }
  if (remaining.size > 0) throw new Error(`Missing objects ${Array.from(remaining).join(", ")}`);
  process.exit(0);
}
if (!needle || roots.length === 0) throw new Error("Pass a search string and at least one path.");

for (const root of roots) {
  const pending = [root];
  while (pending.length > 0) {
    const path = pending.pop();
    const info = await stat(path);
    if (info.isDirectory()) {
      for (const entry of await readdir(path, { withFileTypes: true })) {
        if (!entry.isSymbolicLink()) pending.push(join(path, entry.name));
      }
      continue;
    }
    if (!/\.(?:[cm]?[jt]s|rs|json)$/.test(path) || info.size > 1_000_000) continue;
    const lines = (await readFile(path, "utf8")).split("\n");
    for (const [index, line] of lines.entries()) {
      if (line.includes(needle)) console.log(`${path}:${index + 1}:${line.trim()}`);
    }
  }
}
