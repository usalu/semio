import { readdir } from "node:fs/promises";
import { join } from "node:path";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const POLICY = schema.definitions.Policy.const, KIND_TEXT = [undefined, "d", "f", "l", "o"], REMOVED = -2;
const kindOf = entry => entry.isSymbolicLink() ? 3 : entry.isDirectory() ? 1 : entry.isFile() ? 2 : 4;
const relativeOf = (parent, name) => parent === "" ? name : parent + "/" + name;
const parentOf = path => { const at = path.lastIndexOf("/"); return at < 0 ? "" : path.slice(0, at); };
const grown = (array, need) => { if (need <= array.length) return array; const next = new array.constructor(Math.max(need, array.length * 2, 1024)); next.set(array); return next; };
const trimmed = (array, length) => array.slice(0, length);

/** 🗜️ The growing store of one index: names are interned once for all versions of the index (append only), a directory is an integer with a parent, a name, and a run of entries in three flat arrays (name id, kind code, child directory id). */
function createStoreV1(names) {
  const store = { names, directories: 0, entries: 0, parent: new Int32Array(1024), name: new Int32Array(1024), start: new Int32Array(1024), count: new Int32Array(1024), entryName: new Int32Array(4096), entryKind: new Uint8Array(4096), entryChild: new Int32Array(4096) };
  store.intern = text => { let id = names.map.get(text); if (id === undefined) { id = names.list.length; names.list.push(text); names.map.set(text, id); } return id; };
  store.newDirectory = (parent, name) => { const id = store.directories++; store.parent = grown(store.parent, id + 1); store.name = grown(store.name, id + 1); store.start = grown(store.start, id + 1); store.count = grown(store.count, id + 1); store.parent[id] = parent; store.name[id] = name; store.start[id] = 0; store.count[id] = 0; return id; };
  store.append = rows => { const at = store.entries; store.entries += rows.length; store.entryName = grown(store.entryName, store.entries); store.entryKind = grown(store.entryKind, store.entries); store.entryChild = grown(store.entryChild, store.entries); rows.forEach((row, offset) => { store.entryName[at + offset] = row.name; store.entryKind[at + offset] = row.kind; store.entryChild[at + offset] = row.child; }); return at; };
  return store;
}
const sealV1 = (root, descend, store, reads) => Object.freeze({ root, descend, reads, directoryCount: store.directories - removedCountV1(store), names: store.names, directories: store.directories, entries: store.entries, parent: trimmed(store.parent, store.directories), name: trimmed(store.name, store.directories), start: trimmed(store.start, store.directories), count: trimmed(store.count, store.directories), entryName: trimmed(store.entryName, store.entries), entryKind: trimmed(store.entryKind, store.entries), entryChild: trimmed(store.entryChild, store.entries) });
const removedCountV1 = store => { let removed = 0; for (let id = 0; id < store.directories; id++) if (store.parent[id] === REMOVED) removed++; return removed; };
const storeOfV1 = index => { const store = createStoreV1(index.names); store.directories = index.directories; store.entries = index.entries; store.parent = Int32Array.from(index.parent); store.name = Int32Array.from(index.name); store.start = Int32Array.from(index.start); store.count = Int32Array.from(index.count); store.entryName = Int32Array.from(index.entryName); store.entryKind = Uint8Array.from(index.entryKind); store.entryChild = Int32Array.from(index.entryChild); return store; };
const pathOfV1 = (store, id) => { const parts = []; for (let at = id; at > 0; at = store.parent[at]) parts.push(store.names.list[store.name[at]]); return parts.reverse().join("/"); };
const compare = (left, right) => left < right ? -1 : left > right ? 1 : 0;

/** 📇️ Reads the directories below `starts` (pairs of path and directory id) once each, concurrently and cancellable, and stores their entries; returns the number of directory reads. A directory is entered when `descend(path, name)` says so; a link is listed, never entered.
 * @see ./🧪️tests/🟦️.ts */
async function walkV1(root, store, starts, { descend, readDirectory, signal, progress }) {
  const pending = [...starts];
  let reads = 0, active = 0, failure;
  await new Promise(resolve => {
    const pump = () => {
      while (active < POLICY.concurrency && pending.length > 0 && failure === undefined) {
        const { path, id } = pending.pop();
        active++;
        (async () => {
          signal?.throwIfAborted();
          const found = await readDirectory(join(root, path));
          reads++;
          const rows = found.map(entry => ({ text: entry.name, kind: kindOf(entry) })).sort((a, b) => compare(a.text, b.text)), stored = [];
          for (const row of rows) {
            let child = -1;
            if (row.kind === 1 && descend(relativeOf(path, row.text), row.text)) { child = store.newDirectory(id, store.intern(row.text)); pending.push({ path: relativeOf(path, row.text), id: child }); }
            stored.push({ name: store.intern(row.text), kind: row.kind, child });
          }
          store.start[id] = store.append(stored); store.count[id] = stored.length;
          if (reads % POLICY.progressEvery === 0) await progress?.({ phase: "directory-index", done: reads, total: reads + pending.length });
        })().catch(error => { failure ??= error; }).finally(() => { active--; if (failure !== undefined || (pending.length === 0 && active === 0)) resolve(); else pump(); });
      }
      if (pending.length === 0 && active === 0) resolve();
    };
    pump();
  });
  if (failure !== undefined) throw failure;
  return reads;
}

const readDefault = path => readdir(path, { withFileTypes: true });

/** 📇️ Builds the index of a slice by one full walk. */
export async function buildDirectoryIndexV1({ root, descend = () => true, readDirectory = readDefault, signal, progress }) {
  const store = createStoreV1({ list: [""], map: new Map([["", 0]]) });
  store.newDirectory(-1, 0);
  const reads = await walkV1(root, store, [{ path: "", id: 0 }], { descend, readDirectory, signal, progress });
  await progress?.({ phase: "directory-index", done: reads, total: reads });
  return sealV1(root, descend, store, reads);
}

const findChildV1 = (index, directory, name) => {
  const names = index.names.list;
  let low = index.start[directory], high = low + index.count[directory] - 1;
  while (low <= high) { const mid = (low + high) >> 1, order = compare(names[index.entryName[mid]], name); if (order === 0) return mid; if (order < 0) low = mid + 1; else high = mid - 1; }
  return -1;
};
const directoryOfV1 = (index, path) => {
  let id = 0;
  if (path === "") return id;
  for (const part of path.split("/")) { const at = findChildV1(index, id, part); if (at < 0 || index.entryKind[at] !== 1 || index.entryChild[at] < 0) return -1; id = index.entryChild[at]; }
  return id;
};

/** 📇️ The entries of one directory of the index (`{ n, k }`, sorted by name), or `undefined` when the index holds no such directory. */
export function entriesOfV1(index, directory) {
  const id = directoryOfV1(index, directory);
  if (id < 0) return undefined;
  const rows = [];
  for (let at = index.start[id]; at < index.start[id] + index.count[id]; at++) rows.push({ n: index.names.list[index.entryName[at]], k: KIND_TEXT[index.entryKind[at]] });
  return rows;
}

/** 📇️ Every indexed directory as a relative path, in walk order. */
export function directoryPathsV1(index) {
  const paths = [];
  const visit = (id, path) => { paths.push(path); for (let at = index.start[id]; at < index.start[id] + index.count[id]; at++) if (index.entryChild[at] >= 0) visit(index.entryChild[at], relativeOf(path, index.names.list[index.entryName[at]])); };
  visit(0, "");
  return paths;
}

/** 📇️ Visits every entry of the index in path order; `visit(path, kind, name)` may return `false` for a directory to skip its subtree. No file system access. */
export function walkDirectoryIndexV1(index, visit) {
  const stack = [{ id: 0, path: "" }];
  while (stack.length > 0) {
    const { id, path } = stack.pop();
    for (let at = index.start[id] + index.count[id] - 1; at >= index.start[id]; at--) {
      const name = index.names.list[index.entryName[at]], entry = relativeOf(path, name), kind = index.entryKind[at];
      if (visit(entry, KIND_TEXT[kind], name) !== false && kind === 1 && index.entryChild[at] >= 0) stack.push({ id: index.entryChild[at], path: entry });
    }
  }
}

const dropV1 = (store, id) => { const pending = [id]; while (pending.length > 0) { const at = pending.pop(); for (let entry = store.start[at]; entry < store.start[at] + store.count[at]; entry++) if (store.entryChild[entry] >= 0) pending.push(store.entryChild[entry]); store.parent[at] = REMOVED; store.count[at] = 0; } };

/** 📇️ A new index after a change feed: only the directories that contain a changed path are read again (and a new directory is read below itself); a gap in the feed (`gap: true`) is one full walk. The old index stays valid and unchanged. */
export async function refreshDirectoryIndexV1(index, { paths, gap = false }, { readDirectory = readDefault, signal, progress } = {}) {
  if (gap) return buildDirectoryIndexV1({ root: index.root, descend: index.descend, readDirectory, signal, progress });
  const store = storeOfV1(index), changed = new Set();
  for (const path of paths) { const parent = parentOf(path); if (directoryOfV1(index, parent) >= 0) changed.add(parent); }
  let reads = 0;
  for (const path of [...changed].sort()) {
    signal?.throwIfAborted();
    const id = directoryOfV1(index, path);
    let found;
    try { found = await readDirectory(join(index.root, path)); } catch (error) { if (error?.code === "ENOENT" || error?.code === "ENOTDIR") { dropV1(store, id); continue; } throw error; }
    reads++;
    const rows = found.map(entry => ({ text: entry.name, kind: kindOf(entry) })).sort((a, b) => compare(a.text, b.text)), old = new Map();
    for (let at = store.start[id]; at < store.start[id] + store.count[id]; at++) if (store.entryChild[at] >= 0) old.set(store.names.list[store.entryName[at]], store.entryChild[at]);
    const stored = [], fresh = [];
    for (const row of rows) {
      let child = -1;
      if (row.kind === 1 && old.has(row.text)) { child = old.get(row.text); old.delete(row.text); }
      else if (row.kind === 1 && index.descend(relativeOf(path, row.text), row.text)) { child = store.newDirectory(id, store.intern(row.text)); fresh.push({ path: relativeOf(path, row.text), id: child }); }
      stored.push({ name: store.intern(row.text), kind: row.kind, child });
    }
    for (const gone of old.values()) dropV1(store, gone);
    store.start[id] = store.append(stored); store.count[id] = stored.length;
    if (fresh.length > 0) reads += await walkV1(index.root, store, fresh, { descend: index.descend, readDirectory, signal, progress });
  }
  await progress?.({ phase: "directory-index", done: reads, total: reads });
  return sealV1(index.root, index.descend, store, reads);
}
