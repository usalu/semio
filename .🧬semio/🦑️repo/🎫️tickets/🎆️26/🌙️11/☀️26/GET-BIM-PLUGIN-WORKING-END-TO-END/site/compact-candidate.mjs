import { createHash, randomBytes } from "node:crypto";
import { constants } from "node:fs";
import { lstat, link, mkdir, open, readFile, readdir, rename, rm, unlink } from "node:fs/promises";
import { dirname, isAbsolute, join, parse, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const generated = resolve(dirname(fileURLToPath(import.meta.url)), "../🗑️generated");
const MAX_ENTRIES = 100000;
const MAX_FILE = 268435456;
const MAX_TOTAL = 4294967296;
const MAX_MANIFEST = 33554432;
const MAX_SEAL = 1048576;
const CHUNK = 65536;

const order = (a, b) => a < b ? -1 : a > b ? 1 : 0;
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const cancelled = signal => signal?.throwIfAborted();
const alias = path => path.toLowerCase().normalize("NFC");

function checkPath(path, limit) {
  if (!isAbsolute(path) || path.length > limit || path.normalize("NFD").length > limit) {
    throw Error("Candidate physical path exceeds bound");
  }
}

function logical(path) {
  if (typeof path !== "string" || !path || path.length > 4096 || path !== path.normalize("NFC") ||
      path.split("/").some(part => !part || part === "." || part === ".." ||
        /[<>:"\\|?*%#\u0000-\u001f\u007f]/u.test(part) || /[ .]$/u.test(part) ||
        /^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/iu.test(part) ||
        part.length > 255 || new TextEncoder().encode(part).length > 255)) {
    throw Error("Invalid logical candidate path");
  }
  return path;
}

async function physical(path) {
  const full = resolve(path);
  const base = parse(full).root;
  const parts = full.slice(base.length).split(/[\\/]/u).filter(Boolean);
  let current = base;
  for (const part of parts) {
    current = join(current, part);
    if ((await lstat(current)).isSymbolicLink()) throw Error("Symlink in candidate path");
  }
}

function optionsLimit(options) {
  const limit = options.maxPathUnits ?? 256;
  if (!Number.isSafeInteger(limit) || limit < 1 || limit > 256) throw Error("Invalid path bound");
  return limit;
}

function candidateRoot(root, limit) {
  if (typeof root !== "string" || !isAbsolute(root) || dirname(resolve(root)) !== generated) {
    throw Error("Fresh direct generated child required");
  }
  const path = resolve(root);
  for (const name of [path, join(path, "objects"), join(path, "objects", "0".repeat(64)),
    join(path, "objects", ".temporary-000000"), join(path, "manifest.json"),
    join(path, ".manifest.tmp"), join(path, ".semio-site.json")]) checkPath(name, limit);
  return path;
}

function canonical(entries) {
  return JSON.stringify({ version: 1, entries }) + "\n";
}

function validateRows(entries) {
  if (!Array.isArray(entries) || entries.length > MAX_ENTRIES) throw Error("Candidate entry count exceeds bound");
  const seen = new Set();
  let total = 0;
  let previous;
  for (const row of entries) {
    if (!row || Object.keys(row).join(",") !== "path,sha256,bytes") throw Error("Invalid candidate row");
    logical(row.path);
    if (previous !== undefined && order(previous, row.path) >= 0) throw Error("Candidate paths not canonical");
    previous = row.path;
    const key = alias(row.path);
    if (seen.has(key)) throw Error("Aliased candidate path");
    seen.add(key);
    if (!/^[a-f0-9]{64}$/u.test(row.sha256) || !Number.isSafeInteger(row.bytes) ||
        row.bytes < 0 || row.bytes > MAX_FILE || (total += row.bytes) > MAX_TOTAL) {
      throw Error("Invalid candidate content");
    }
  }
  for (const key of seen) {
    const parts = key.split("/");
    for (let i = 1; i < parts.length; i++) {
      if (seen.has(parts.slice(0, i).join("/"))) throw Error("Candidate file is a parent path");
    }
  }
}

function sameFile(a, b) {
  return a.dev === b.dev && a.ino === b.ino && a.size === b.size &&
    a.mtimeMs === b.mtimeMs && a.ctimeMs === b.ctimeMs;
}

async function hashHandle(file, signal, progress, output) {
  const before = await file.stat();
  if (!before.isFile() || before.size > MAX_FILE) throw Error("Bounded regular file required");
  const hash = createHash("sha256");
  const buffer = Buffer.allocUnsafe(CHUNK);
  let position = 0;
  while (position < before.size) {
    cancelled(signal);
    const { bytesRead } = await file.read(buffer, 0, Math.min(buffer.length, before.size - position), position);
    if (!bytesRead) throw Error("Source truncated during capture");
    hash.update(buffer.subarray(0, bytesRead));
    if (output) {
      let written = 0;
      while (written < bytesRead) {
        const part = await output.write(buffer, written, bytesRead - written);
        if (!part.bytesWritten) throw Error("Short write");
        written += part.bytesWritten;
      }
    }
    position += bytesRead;
    progress?.(position);
  }
  cancelled(signal);
  const after = await file.stat();
  if (!sameFile(before, after)) throw Error("Source changed during capture");
  return { sha256: hash.digest("hex"), bytes: position, stat: after };
}

async function openRegular(path) {
  await physical(path);
  const file = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  const info = await file.stat();
  if (!info.isFile()) {
    await file.close();
    throw Error("Regular file required");
  }
  return file;
}

async function checkedFile(path, signal, copy, progress) {
  cancelled(signal);
  const file = await openRegular(path);
  let output;
  try {
    if (copy) output = await open(copy, "wx", 0o600);
    return await hashHandle(file, signal, progress, output);
  } finally {
    await output?.close();
    await file.close();
  }
}

export async function writeCandidate(root, entries, options = {}) {
  const target = candidateRoot(root, optionsLimit(options));
  const rows = [];
  const seen = new Set();
  let created;
  let total = 0;
  let index = 0;
  try {
    cancelled(options.signal);
    await physical(generated);
    await mkdir(target);
    created = await lstat(target);
    await mkdir(join(target, "objects"));
    for await (const entry of entries) {
      cancelled(options.signal);
      if (index >= MAX_ENTRIES) throw Error("Candidate entry count exceeds bound");
      const path = logical(entry.path);
      const key = alias(path);
      if (seen.has(key)) throw Error("Aliased candidate path");
      seen.add(key);
      const temp = join(target, "objects", ".temporary-" + String(index).padStart(6, "0"));
      let info;
      if (typeof entry.source === "string") {
        if (!isAbsolute(entry.source)) throw Error("Absolute source required");
        info = await checkedFile(entry.source, options.signal, temp,
          bytes => options.onProgress?.({ files: index, bytes: total + bytes, path }));
      } else if (entry.source instanceof Uint8Array) {
        if (entry.source.byteLength > MAX_FILE) throw Error("Candidate file exceeds bound");
        const file = await open(temp, "wx", 0o600);
        try { await file.writeFile(entry.source); } finally { await file.close(); }
        info = await checkedFile(temp, options.signal);
      } else {
        throw Error("Candidate source required");
      }
      if ((entry.expectedSha256 !== undefined && entry.expectedSha256 !== info.sha256) ||
          (entry.expectedBytes !== undefined && entry.expectedBytes !== info.bytes)) {
        throw Error("Candidate source differs from expected");
      }
      total += info.bytes;
      if (total > MAX_TOTAL) throw Error("Candidate total exceeds bound");
      const destination = join(target, "objects", info.sha256);
      try {
        await lstat(destination);
        const existing = await checkedFile(destination, options.signal);
        if (existing.sha256 !== info.sha256 || existing.bytes !== info.bytes) throw Error("Object collision");
        await unlink(temp);
      } catch (error) {
        if (error?.code !== "ENOENT") throw error;
        await rename(temp, destination);
      }
      rows.push({ path, sha256: info.sha256, bytes: info.bytes });
      index++;
      options.onProgress?.({ files: index, bytes: total, path });
    }
    rows.sort((a, b) => order(a.path, b.path));
    validateRows(rows);
    const text = canonical(rows);
    if (Buffer.byteLength(text) > MAX_MANIFEST) throw Error("Candidate manifest exceeds bound");
    if (options.seal !== undefined) {
      if (!(options.seal instanceof Uint8Array) || options.seal.byteLength > MAX_SEAL) throw Error("Bounded site seal required");
      const file = await open(join(target, ".semio-site.json"), "wx", 0o600);
      try { await file.writeFile(options.seal); } finally { await file.close(); }
    }
    cancelled(options.signal);
    const file = await open(join(target, ".manifest.tmp"), "wx", 0o600);
    try { await file.writeFile(text); } finally { await file.close(); }
    cancelled(options.signal);
    await rename(join(target, ".manifest.tmp"), join(target, "manifest.json"));
    return Object.freeze({ entries: Object.freeze(rows.map(Object.freeze)), manifestSha256: sha(Buffer.from(text)) });
  } catch (error) {
    if (created) {
      const current = await lstat(target).catch(() => undefined);
      if (current && !current.isSymbolicLink() && current.dev === created.dev && current.ino === created.ino) {
        await rm(target, { recursive: true, force: true });
      }
    }
    throw error;
  }
}

export async function openCandidate(root, options = {}) {
  const target = candidateRoot(root, optionsLimit(options));
  cancelled(options.signal);
  await physical(target);
  await physical(join(target, "objects"));
  await physical(join(target, "manifest.json"));
  const names = await readdir(target);
  if (names.some(name => !["objects", "manifest.json", ".semio-site.json"].includes(name))) throw Error("Unexpected candidate member");
  if (names.includes(".semio-site.json")) {
    const seal = join(target, ".semio-site.json");
    await physical(seal);
    const info = await lstat(seal);
    if (!info.isFile() || info.size > MAX_SEAL) throw Error("Invalid site seal");
  }
  const manifestPath = join(target, "manifest.json");
  const manifest = await openRegular(manifestPath);
  let text;
  try {
    const before = await manifest.stat();
    if (before.size > MAX_MANIFEST) throw Error("Invalid candidate manifest");
    const buffer = Buffer.alloc(before.size);
    let at = 0;
    while (at < buffer.length) {
      cancelled(options.signal);
      const { bytesRead } = await manifest.read(buffer, at, buffer.length - at, at);
      if (!bytesRead) throw Error("Truncated candidate manifest");
      at += bytesRead;
    }
    if (!sameFile(before, await manifest.stat())) throw Error("Candidate manifest changed");
    text = buffer.toString("utf8");
  } finally {
    await manifest.close();
  }
  const data = JSON.parse(text);
  if (!data || Object.keys(data).join(",") !== "version,entries" || data.version !== 1) throw Error("Invalid candidate manifest");
  validateRows(data.entries);
  if (text !== canonical(data.entries)) throw Error("Noncanonical candidate manifest");
  const manifestSha256 = sha(Buffer.from(text));
  if (options.expectedManifestSha256 !== undefined && options.expectedManifestSha256 !== manifestSha256) {
    throw Error("Candidate manifest pin mismatch");
  }
  const byPath = new Map(data.entries.map(row => [row.path, Object.freeze(row)]));
  const objects = await readdir(join(target, "objects"));
  const expected = new Set(data.entries.map(row => row.sha256));
  if (objects.length !== expected.size || objects.some(name => !expected.has(name))) throw Error("Unexpected candidate object");
  const verified = new Map();
  let done = 0;
  for (const row of data.entries) {
    cancelled(options.signal);
    const object = join(target, "objects", row.sha256);
    let actual = verified.get(row.sha256);
    if (actual) {
      await physical(object);
      if (!sameFile(actual.stat, await lstat(object))) actual = undefined;
    }
    if (!actual) {
      actual = await checkedFile(object, options.signal, undefined,
        bytes => options.onProgress?.({ files: done, bytes, path: row.path }));
      verified.set(row.sha256, actual);
    }
    if (actual.sha256 !== row.sha256 || actual.bytes !== row.bytes) throw Error("Candidate object mismatch");
    options.onProgress?.({ files: ++done, path: row.path });
  }
  const entryOf = path => {
    const row = byPath.get(logical(path));
    if (!row) throw Error("Unknown candidate path");
    return row;
  };
  const backingPath = path => join(target, "objects", entryOf(path).sha256);
  const openFile = async path => {
    const row = entryOf(path);
    cancelled(options.signal);
    const handle = await openRegular(backingPath(path));
    try {
      const actual = await hashHandle(handle, options.signal, bytes => options.onProgress?.({ bytes, path }));
      if (actual.sha256 !== row.sha256 || actual.bytes !== row.bytes) throw Error("Candidate object mismatch");
      return Object.freeze({ handle, bytes: row.bytes, sha256: row.sha256 });
    } catch (error) {
      await handle.close();
      throw error;
    }
  };
  const copyFileTo = async (path, destination, copyOptions = {}) => {
    const limit = optionsLimit(copyOptions);
    if (!isAbsolute(copyOptions.root ?? "") || !isAbsolute(destination)) throw Error("Absolute destination root required");
    const root = resolve(copyOptions.root);
    const file = resolve(destination);
    const part = relative(root, file);
    if (!part || part === ".." || part.startsWith(".." + sep) || isAbsolute(part) || part.split(sep).join("/") !== logical(path)) throw Error("Destination does not match logical path");
    checkPath(root, limit);
    checkPath(file, limit);
    await physical(root);
    await physical(dirname(file));
    const temp = join(dirname(file), ".c-" + randomBytes(8).toString("hex"));
    checkPath(temp, limit);
    const source = await openFile(path);
    let output;
    let created;
    try {
      cancelled(copyOptions.signal);
      output = await open(temp, "wx", 0o600);
      created = await output.stat();
      const actual = await hashHandle(source.handle, copyOptions.signal,
        bytes => copyOptions.onProgress?.({ bytes, path }), output);
      if (actual.sha256 !== source.sha256 || actual.bytes !== source.bytes) throw Error("Candidate object changed during copy");
      await output.close();
      output = undefined;
      const copied = await checkedFile(temp, copyOptions.signal);
      if (copied.sha256 !== source.sha256 || copied.bytes !== source.bytes) throw Error("Candidate copy mismatch");
      cancelled(copyOptions.signal);
      await link(temp, file);
      try {
        await unlink(temp);
      } catch (error) {
        const published = await lstat(file).catch(() => undefined);
        if (published && !published.isSymbolicLink() && published.dev === created.dev && published.ino === created.ino) await unlink(file);
        throw error;
      }
      created = undefined;
      return Object.freeze({ bytes: source.bytes, sha256: source.sha256 });
    } finally {
      await output?.close();
      await source.handle.close();
      if (created) {
        const current = await lstat(temp).catch(() => undefined);
        if (current && !current.isSymbolicLink() && current.dev === created.dev && current.ino === created.ino) {
          await unlink(temp);
        }
      }
    }
  };
  const readVerified = async path => {
    const source = await openFile(path);
    try {
      const buffer = Buffer.alloc(source.bytes);
      let at = 0;
      while (at < buffer.length) {
        cancelled(options.signal);
        const { bytesRead } = await source.handle.read(buffer, at, Math.min(CHUNK, buffer.length - at), at);
        if (!bytesRead) throw Error("Candidate object truncated");
        at += bytesRead;
        options.onProgress?.({ bytes: at, path });
      }
      if (sha(buffer) !== source.sha256) throw Error("Candidate object mismatch");
      return buffer;
    } finally {
      await source.handle.close();
    }
  };
  return Object.freeze({
    entries: Object.freeze([...byPath.values()]),
    manifestSha256,
    backingPath,
    openFile,
    copyFileTo,
    readFile: readVerified,
    resolve: async path => {
      const source = await openFile(path);
      await source.handle.close();
      return backingPath(path);
    },
  });
}
