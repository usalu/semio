/** 🚚️ Stages a verified site into a Pages checkout using a recoverable owned-file transaction. */
import { createHash } from "node:crypto";
import { closeSync, fsyncSync, lstatSync, mkdirSync, openSync, readFileSync, readSync, readdirSync, realpathSync, renameSync, rmdirSync, unlinkSync, writeFileSync, writeSync } from "node:fs";
import { dirname, isAbsolute, join, resolve, sep } from "node:path";
import { acquireResourceLease } from "../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import { normsSiteResourceV1, requireNormsSiteV1 } from "../🔍️site-check/🟦️.ts";

const protectedNames = new Set([".git", ".site-files", "cname", "readme", "readme.md", "site.json"]);
const digestPattern = /^[a-f0-9]{64}$/u;
const maxJournalBytes = 1_000_000, maxRosterBytes = 1_000_000, maxRows = 10_000, chunkBytes = 256 * 1024;
type Row = { path: string; old: string | null; next: string | null };
type Journal = { version: 1; checkout: string; rows: Row[] };
type Options = Readonly<{ leaseDirectory: string; signal?: AbortSignal; progress?: (path: string) => void }>;

const facts = (path: string) => lstatSync(path, { throwIfNoEntry: false });
function hash(path: string, signal?: AbortSignal): string {
  const fd = openSync(path, "r"), digest = createHash("sha256"), buffer = Buffer.allocUnsafe(chunkBytes);
  try {
    for (;;) {
      signal?.throwIfAborted();
      const count = readSync(fd, buffer, 0, buffer.length, null);
      if (!count) return digest.digest("hex");
      digest.update(buffer.subarray(0, count));
    }
  } finally { closeSync(fd); }
}

function copyFile(source: string, destination: string, signal?: AbortSignal): void {
  const input = openSync(source, "r");
  try {
    const output = openSync(destination, "wx"), buffer = Buffer.allocUnsafe(chunkBytes);
    try {
      for (;;) {
        signal?.throwIfAborted();
        const count = readSync(input, buffer, 0, buffer.length, null);
        if (!count) break;
        let written = 0;
        while (written < count) {
          signal?.throwIfAborted();
          const amount = writeSync(output, buffer, written, count - written);
          if (amount <= 0) throw Error("Pages file copy made no progress");
          written += amount;
        }
      }
    } finally { closeSync(output); }
  } finally { closeSync(input); }
}
const textHash = (text: string) => createHash("sha256").update(text).digest("hex");
const rosterText = (paths: readonly string[]) => paths.map(path => path + "\n").join("");

function relativeFile(path: string): string {
  const parts = path.split("/");
  if (!path || path.length > 240 || path.includes("\\") || path.includes(":") || /[\u0000-\u001f\u007f]/u.test(path) || parts.some(part => !part || part === "." || part === "..") || protectedNames.has(parts[0]!.toLowerCase())) {
    throw Error(`Unsafe or protected Pages path: ${path}`);
  }
  return path;
}

function directory(path: string): void {
  const item = lstatSync(path);
  if (!item.isDirectory() || item.isSymbolicLink() || realpathSync(path) !== resolve(path)) throw Error(`Physical directory required: ${path}`);
}

function regularFile(path: string): boolean {
  const item = facts(path);
  if (!item) return false;
  if (!item.isFile() || item.isSymbolicLink() || item.nlink !== 1) throw Error(`Physical file required: ${path}`);
  return true;
}

function physical(root: string, name: string, create = false): string {
  relativeFile(name);
  const parts = name.split("/"), target = join(root, ...parts);
  if (target.length > 256) throw Error(`Pages path exceeds capacity: ${name}`);
  let parent = root;
  for (const part of parts.slice(0, -1)) {
    if (readdirSync(parent).some(item => item !== part && item.normalize("NFC").toLowerCase() === part.normalize("NFC").toLowerCase())) throw Error(`Ambiguous Pages path: ${name}`);
    parent = join(parent, part);
    if (!facts(parent)) {
      if (!create) return target;
      mkdirSync(parent);
    }
    directory(parent);
  }
  const leaf = parts.at(-1)!;
  if (readdirSync(parent).some(item => item !== leaf && item.normalize("NFC").toLowerCase() === leaf.normalize("NFC").toLowerCase())) throw Error(`Ambiguous Pages path: ${name}`);
  regularFile(target);
  return target;
}

function roster(text: string): string[] {
  if (text && !text.endsWith("\n")) throw Error("Complete Pages roster required");
  const paths = text ? text.slice(0, -1).split("\n") : [], seen = new Set<string>();
  for (const path of paths) {
    relativeFile(path);
    const key = path.normalize("NFC").toLowerCase();
    if (seen.has(key)) throw Error("Unique Pages roster required");
    seen.add(key);
  }
  return paths;
}

function sourceFiles(root: string, signal: AbortSignal): string[] {
  const files: string[] = [];
  function walk(base: string): void {
    for (const item of readdirSync(join(root, base), { withFileTypes: true })) {
      signal.throwIfAborted();
      const name = base ? `${base}/${item.name}` : item.name;
      if (!base && protectedNames.has(item.name.toLowerCase())) continue;
      relativeFile(name);
      const path = join(root, name), itemFacts = lstatSync(path);
      if (itemFacts.isSymbolicLink()) throw Error(`Source link refused: ${name}`);
      if (itemFacts.isDirectory()) {
        directory(path);
        walk(name);
      } else if (itemFacts.isFile() && itemFacts.nlink === 1) {
        files.push(name);
        if (files.length >= maxRows) throw Error("Pages source exceeds recovery limits");
      }
      else throw Error(`Physical source file required: ${name}`);
    }
  }
  walk("");
  roster(rosterText(files));
  return files.sort();
}

function targetPath(root: string, path: string, create = false): string {
  if (path !== ".site-files") return physical(root, path, create);
  const target = join(root, path);
  regularFile(target);
  return target;
}

function state(root: string, path: string, create = false, signal?: AbortSignal): string | null {
  const target = targetPath(root, path, create);
  return regularFile(target) ? hash(target, signal) : null;
}

function writeAtomic(tx: string, pending: string, destination: string, content: string): void {
  const file = join(tx, pending);
  writeFileSync(file, content, { flag: "wx" });
  const fd = openSync(file, "r");
  try { fsyncSync(fd); } finally { closeSync(fd); }
  renameSync(file, join(tx, destination));
}

function removeTransactionFile(tx: string, name: string): void {
  const path = join(tx, name);
  if (regularFile(path)) unlinkSync(path);
}

function clearTransaction(tx: string, count: number): void {
  for (let i = 0; i < count; i++) {
    for (const type of ["old", "new", "restore"]) removeTransactionFile(tx, `${type}-${i}`);
  }
  for (const name of ["commit-pending", "rollback-pending", "journal-pending", "journal.json", "committed", "rolledback"]) removeTransactionFile(tx, name);
  rmdirSync(tx);
}

function readJournal(root: string, tx: string): Journal {
  const path = join(tx, "journal.json"), item = lstatSync(path);
  if (!regularFile(path) || item.size > maxJournalBytes) throw Error("Unsafe Pages recovery journal");
  const journal = JSON.parse(readFileSync(path, "utf8")) as Journal;
  if (journal.version !== 1 || journal.checkout !== root || !Array.isArray(journal.rows) || journal.rows.length > maxRows) throw Error("Invalid Pages recovery journal");
  const names = journal.rows.map(row => row.path);
  roster(rosterText(names.filter(path => path !== ".site-files")));
  if (names.filter(path => path === ".site-files").length !== 1) throw Error("Invalid Pages recovery roster");
  for (const row of journal.rows) {
    if ((row.old !== null && !digestPattern.test(row.old)) || (row.next !== null && !digestPattern.test(row.next))) throw Error("Invalid Pages recovery digest");
  }
  return journal;
}

function clearUnpublishedTransaction(tx: string): void {
  for (const name of readdirSync(tx)) {
    if (!/^(?:old|new|restore)-[0-9]+$/u.test(name) && !["journal-pending", "commit-pending", "rollback-pending", "committed", "rolledback"].includes(name)) throw Error("Unrecognised incomplete Pages transaction");
    removeTransactionFile(tx, name);
  }
  rmdirSync(tx);
}

function verifyRecoveryInventory(tx: string, journal: Journal): void {
  const index = journal.rows.findIndex(row => row.path === ".site-files"), row = journal.rows[index]!, backup = join(tx, `old-${index}`);
  if (row.old === null || row.next === null || !regularFile(backup) || lstatSync(backup).size > maxRosterBytes || hash(backup) !== row.old) throw Error("Invalid Pages recovery roster backup");
  const previous = new Set(roster(readFileSync(backup, "utf8")));
  const next = journal.rows.filter(item => item.path !== ".site-files" && item.next !== null).map(item => item.path).sort();
  const names = new Set(journal.rows.map(item => item.path));
  if (textHash(rosterText(next)) !== row.next || [...previous].some(path => !names.has(path)) || journal.rows.some(item => item.path !== ".site-files" && !previous.has(item.path) && (item.old !== null || item.next === null))) throw Error("Pages recovery inventory mismatch");
}

function recover(root: string, tx: string): void {
  if (!facts(tx)) return;
  directory(tx);
  if (!facts(join(tx, "journal.json"))) {
    clearUnpublishedTransaction(tx);
    return;
  }
  const journal = readJournal(root, tx);
  for (const [marker, expected] of [["committed", "next"], ["rolledback", "old"]] as const) {
    const path = join(tx, marker);
    if (!regularFile(path)) continue;
    if (readFileSync(path, "utf8") !== marker + "\n") throw Error("Invalid Pages transaction marker");
    for (const row of journal.rows) if (state(root, row.path) !== row[expected]) throw Error(`Pages file changed after ${marker}: ${row.path}`);
    clearTransaction(tx, journal.rows.length);
    return;
  }
  verifyRecoveryInventory(tx, journal);
  for (const [index, row] of journal.rows.entries()) {
    const backup = join(tx, `old-${index}`);
    if (row.old !== null && (!regularFile(backup) || hash(backup) !== row.old)) throw Error("Invalid Pages recovery backup");
    const current = state(root, row.path);
    if (current !== row.old && current !== row.next) throw Error(`Pages file changed during recovery: ${row.path}`);
  }
  for (const [index, row] of journal.rows.entries()) {
    const current = state(root, row.path, true), target = targetPath(root, row.path, true);
    if (current === row.old) continue;
    if (row.old === null) unlinkSync(target);
    else {
      const restore = join(tx, `restore-${index}`);
      removeTransactionFile(tx, `restore-${index}`);
      copyFile(join(tx, `old-${index}`), restore);
      renameSync(restore, target);
    }
  }
  removeTransactionFile(tx, "rollback-pending");
  writeAtomic(tx, "rollback-pending", "rolledback", "rolledback\n");
  clearTransaction(tx, journal.rows.length);
}

function prepareTransaction(source: string, checkout: string, tx: string, signal: AbortSignal): Journal {
  requireNormsSiteV1(source);
  const rosterPath = targetPath(checkout, ".site-files");
  if (!regularFile(rosterPath) || lstatSync(rosterPath).size > maxRosterBytes) throw Error("Bounded physical Pages roster required");
  const previous = roster(readFileSync(rosterPath, "utf8")), next = sourceFiles(source, signal);
  const oldSet = new Set(previous), nextSet = new Set(next);
  for (const path of next) if (regularFile(physical(checkout, path)) && !oldSet.has(path)) throw Error(`Unowned Pages collision: ${path}`);
  const rows: Row[] = [...new Set([...previous, ...next])].sort().map(path => ({ path, old: state(checkout, path, false, signal), next: nextSet.has(path) ? hash(physical(source, path), signal) : null }));
  rows.push({ path: ".site-files", old: hash(rosterPath, signal), next: textHash(rosterText(next)) });
  const journal: Journal = { version: 1, checkout, rows }, encoded = JSON.stringify(journal);
  if (rows.length > maxRows || Buffer.byteLength(encoded) > maxJournalBytes || Buffer.byteLength(rosterText(next)) > maxRosterBytes) throw Error("Pages transaction exceeds recovery limits");
  signal.throwIfAborted();
  mkdirSync(tx);
  try {
    for (const [index, row] of rows.entries()) {
      signal.throwIfAborted();
      if (row.old !== null) {
        const backup = join(tx, `old-${index}`);
        copyFile(targetPath(checkout, row.path), backup, signal);
        if (hash(backup, signal) !== row.old) throw Error(`Pages input changed: ${row.path}`);
      }
      if (row.next !== null) {
        const staged = join(tx, `new-${index}`);
        if (row.path === ".site-files") writeFileSync(staged, rosterText(next), { flag: "wx" });
        else copyFile(physical(source, row.path), staged, signal);
        if (hash(staged, signal) !== row.next) throw Error(`Site input changed: ${row.path}`);
      }
    }
    writeAtomic(tx, "journal-pending", "journal.json", encoded);
    return journal;
  } catch (error) {
    if (!facts(join(tx, "journal.json"))) clearUnpublishedTransaction(tx);
    throw error;
  }
}

function applyTransaction(checkout: string, tx: string, journal: Journal, signal: AbortSignal, progress?: (path: string) => void): void {
  for (const [index, row] of journal.rows.entries()) {
    signal.throwIfAborted();
    const current = state(checkout, row.path, true, signal), target = targetPath(checkout, row.path, true);
    if (current !== row.old) throw Error(`Pages file changed: ${row.path}`);
    if (row.next === null) {
      if (current !== null) unlinkSync(target);
    } else {
      const staged = join(tx, `new-${index}`);
      if (!regularFile(staged) || hash(staged, signal) !== row.next) throw Error(`Staged Pages file changed: ${row.path}`);
      renameSync(staged, target);
    }
    progress?.(row.path);
  }
  writeAtomic(tx, "commit-pending", "committed", "committed\n");
  clearTransaction(tx, journal.rows.length);
}

/** 🔒️ Verifies, preflights and atomically replaces only previously owned Pages files. */
export async function stageNormsPagesV1(source: string, checkout: string, options: Options): Promise<void> {
  const signal = options.signal ?? new AbortController().signal;
  signal.throwIfAborted();
  if (!isAbsolute(source) || !isAbsolute(checkout)) throw Error("Absolute site and checkout paths required");
  source = resolve(source);
  checkout = resolve(checkout);
  directory(source);
  directory(checkout);
  if (lstatSync(dirname(checkout)).dev !== lstatSync(checkout).dev) throw Error("Pages checkout and transaction must share a filesystem");
  if (source === checkout || source.startsWith(checkout + sep) || checkout.startsWith(source + sep)) throw Error("Separate site and checkout required");
  const git = lstatSync(join(checkout, ".git"));
  if (!git.isDirectory() || git.isSymbolicLink()) throw Error("Physical Pages checkout required");
  const tx = join(dirname(checkout), `.norms-pages-${textHash(checkout).slice(0, 16)}`);
  const sourceLease = await acquireResourceLease({ directory: options.leaseDirectory, resource: normsSiteResourceV1(source), mode: "shared", signal });
  try {
    const lease = await acquireResourceLease({ directory: options.leaseDirectory, resource: normsSiteResourceV1(checkout), mode: "exclusive", signal });
    try {
      recover(checkout, tx);
      signal.throwIfAborted();
      const journal = prepareTransaction(source, checkout, tx, signal);
      try { applyTransaction(checkout, tx, journal, signal, options.progress); }
      catch (error) {
        try { recover(checkout, tx); }
        catch (recovery) { throw new AggregateError([error, recovery], `Pages recovery retained at ${tx}`); }
        throw error;
      }
    } finally { lease.release(); }
  } finally { sourceLease.release(); }
}
