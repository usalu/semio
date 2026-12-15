import {mkdir, readdir, readFile, rename, rm, writeFile} from "node:fs/promises";
import {dirname, join, resolve, sep} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type: "json"};
import {refuseNativeBuildV1} from "../📖️texts/🟦️.ts";

const policy = schema.definitions.Policy.const;

/** 🔀️ What one pass over a build directory did: dep-info files read, rewritten to the current root, and dropped so Cargo rebuilds their unit. */
export type SnapshotRebaseV1 = Readonly<{scanned: number; rewritten: number; invalidated: number; from: string | undefined}>;

type Entry = Readonly<{type: number; path: string; checksum: Buffer | undefined; at: number; end: number}>;
type Parsed = Readonly<{head: Buffer; entries: readonly Entry[]; tail: Buffer}>;

const under = (path: string, root: string): boolean => path === root || path.startsWith(root + sep);

/** 🧩️ Splits Cargo's binary dep-info (`u32 version`, `0xff`, `u8 checksums`, `u32 count`, then `u8 type`, `u32 length`, path and an optional `u8 1`, `u64 size`, `u32 length`, digest per entry) into its path entries; `undefined` when it is not that format.
 * @see https://github.com/rust-lang/cargo/blob/master/src/cargo/core/compiler/fingerprint/dep_info.rs */
export function parseDepInfoV1(bytes: Buffer): Parsed | undefined {
  if (bytes.length < 10 || bytes.readUInt32LE(0) !== policy.depInfoVersion || bytes[4] !== policy.depInfoMagic || bytes[5]! > 1) return undefined;
  const checksums = bytes[5] === 1, count = bytes.readUInt32LE(6), entries: Entry[] = [];
  let at = 10;
  for (let index = 0; index < count; index++) {
    const start = at;
    if (at + 5 > bytes.length) return undefined;
    const type = bytes[at]!, length = bytes.readUInt32LE(at + 1);
    at += 5;
    if (at + length > bytes.length) return undefined;
    const path = bytes.toString("utf8", at, at + length);
    at += length;
    let checksum: Buffer | undefined;
    if (checksums) {
      if (at + 1 > bytes.length) return undefined;
      const present = bytes[at++]!;
      if (present > 1) return undefined;
      if (present === 1) {
        if (at + 12 > bytes.length) return undefined;
        const size = bytes.readUInt32LE(at + 8);
        if (at + 12 + size > bytes.length) return undefined;
        checksum = bytes.subarray(at, at + 12 + size);
        at += 12 + size;
      }
    }
    entries.push({type, path, checksum, at: start, end: at});
  }
  return {head: bytes.subarray(0, 10), entries, tail: bytes.subarray(at)};
}

/** 🧵️ The dep-info with every recorded path below `from` renamed to the same path below `to`: the same bytes when no path lies below `from`, `undefined` when the bytes are not dep-info. Digests and the environment tail stay as recorded, so Cargo compares them against the files of the new root. */
export function rebaseDepInfoV1(bytes: Buffer, from: string, to: string): Buffer | undefined {
  const parsed = parseDepInfoV1(bytes);
  if (parsed === undefined) return undefined;
  if (!parsed.entries.some(entry => under(entry.path, from))) return bytes;
  const parts: Buffer[] = [parsed.head];
  for (const entry of parsed.entries) {
    const path = Buffer.from(under(entry.path, from) ? to + entry.path.slice(from.length) : entry.path, "utf8"), prefix = Buffer.alloc(5);
    prefix[0] = entry.type;
    prefix.writeUInt32LE(path.length, 1);
    parts.push(prefix, path, ...(entry.checksum === undefined ? (parsed.head[5] === 1 ? [Buffer.from([0])] : []) : [Buffer.from([1]), entry.checksum]));
  }
  parts.push(parsed.tail);
  return Buffer.concat(parts);
}

/** 🚧️ Whether the dep-info names a file below a sibling of `root` (another snapshot of the same parent) or is not dep-info at all: such a unit cannot be rebased and is dropped. */
export function depInfoForeignV1(bytes: Buffer, root: string): boolean {
  const parsed = parseDepInfoV1(bytes);
  return parsed === undefined || parsed.entries.some(entry => under(entry.path, dirname(root)) && !under(entry.path, root) && entry.path !== dirname(root));
}

async function readMarker(directory: string): Promise<string | undefined> {
  try {
    const value = JSON.parse(await readFile(join(directory, policy.marker), "utf8")) as {version?: unknown; root?: unknown};
    return value.version === 1 && typeof value.root === "string" ? value.root : undefined;
  } catch {return undefined;}
}

async function writeMarker(directory: string, root: string): Promise<void> {
  const target = join(directory, policy.marker), temporary = `${target}.${process.pid}.tmp`;
  await mkdir(directory, {recursive: true});
  await writeFile(temporary, JSON.stringify({version: 1, root}) + "\n");
  await rename(temporary, target);
}

async function* fingerprints(directory: string, depth: number, state: {directories: number}, check: () => void): AsyncGenerator<string> {
  check();
  if (++state.directories > policy.maximumDirectories || depth > policy.maximumDepth) throw refuseNativeBuildV1("invalid", "snapshot-rebase.scan-exceeds-its-bound");
  let children;
  try {children = await readdir(directory, {withFileTypes: true});} catch {return;}
  for (const child of children) {
    if (!child.isDirectory() || policy.skipped.includes(child.name)) continue;
    const path = join(directory, child.name);
    if (child.name === policy.fingerprintDirectory) yield path;
    else yield* fingerprints(path, depth + 1, state, check);
  }
}

/** 🔀️ Names a build directory's dep-info for the snapshot root that builds from it now. Cargo records sources outside the package root by absolute path and, with checksum freshness, re-hashes those files of the root that built the unit; a build from another root would then call a unit fresh whose new sources it never read. Before Cargo runs, every `fingerprint/dep-*` file has the root recorded in the marker renamed to `root`; without a marker the files that name a sibling snapshot are dropped, so Cargo rebuilds (and the unit cache re-admits) those units. The marker is written last, so an interrupted pass is repeated and every step is idempotent. Bounded by `maximumDirectories`, `maximumDepInfoFiles` and `maximumDepInfoBytes` and cancelled through `check`, which throws.
 * @see ./🧬️schema/🔣️.json */
export async function rebaseBuildDirectoryToSnapshotV1(input: Readonly<{buildDirectory: string; root: string; check: () => void; progress?: (scanned: number) => void}>): Promise<SnapshotRebaseV1> {
  const root = resolve(input.root), directory = resolve(input.buildDirectory), from = await readMarker(directory);
  if (from === root) return {scanned: 0, rewritten: 0, invalidated: 0, from};
  let scanned = 0, rewritten = 0, invalidated = 0;
  const state = {directories: 0};
  for await (const fingerprint of fingerprints(directory, 0, state, input.check)) {
    for (const child of await readdir(fingerprint, {withFileTypes: true})) {
      input.check();
      if (!child.isFile() || !child.name.startsWith(policy.depInfoPrefix)) continue;
      if (++scanned > policy.maximumDepInfoFiles) throw refuseNativeBuildV1("invalid", "snapshot-rebase.scan-exceeds-its-bound");
      input.progress?.(scanned);
      const file = join(fingerprint, child.name);
      let bytes: Buffer;
      try {bytes = await readFile(file);} catch {continue;}
      const next = bytes.length > policy.maximumDepInfoBytes ? undefined : from === undefined ? (depInfoForeignV1(bytes, root) ? undefined : bytes) : rebaseDepInfoV1(bytes, from, root);
      if (next === undefined) {await rm(file, {force: true}); invalidated++;}
      else if (next !== bytes) {
        const temporary = `${file}.${process.pid}.tmp`;
        await writeFile(temporary, next);
        await rename(temporary, file);
        rewritten++;
      }
    }
  }
  input.check();
  await writeMarker(directory, root);
  return {scanned, rewritten, invalidated, from};
}
