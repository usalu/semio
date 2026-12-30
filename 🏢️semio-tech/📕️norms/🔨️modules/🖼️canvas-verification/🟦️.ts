/** 🔐️ Compares held Canvas products with the corresponding files of the verified Norms source cut. */
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, open } from "node:fs/promises";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import type { RuntimeAssetStageTree } from "../../../../🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts";
import type { RepositoryArtifactGroupMemberV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📚️group/🟦️.ts";

const maximumFileBytes = 100_000_000;

async function fileDigest(path: string, signal: AbortSignal): Promise<string> {
  signal.throwIfAborted();
  const before = await lstat(path, { bigint: true });
  if (!before.isFile() || before.isSymbolicLink() || before.size >= BigInt(maximumFileBytes)) throw Error(`Bounded physical Canvas file required: ${path}`);
  const file = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  const same = (item: typeof before) => item.isFile() && item.dev === before.dev && item.ino === before.ino && item.size === before.size && item.mtimeNs === before.mtimeNs && item.ctimeNs === before.ctimeNs;
  try {
    if (!same(await file.stat({ bigint: true }))) throw Error(`Canvas file changed: ${path}`);
    const digest = createHash("sha256"), buffer = Buffer.allocUnsafe(64 * 1024);
    let offset = 0;
    while (offset < Number(before.size)) {
      signal.throwIfAborted();
      const count = await file.read(buffer, 0, Math.min(buffer.length, Number(before.size) - offset), offset);
      if (!count.bytesRead) throw Error(`Canvas file shortened: ${path}`);
      digest.update(buffer.subarray(0, count.bytesRead));
      offset += count.bytesRead;
    }
    signal.throwIfAborted();
    if (!same(await file.stat({ bigint: true })) || !same(await lstat(path, { bigint: true }))) throw Error(`Canvas file changed: ${path}`);
    return digest.digest("hex");
  } finally { await file.close(); }
}

/** 🧾️ Requires each held tree's owner and exact inventory, then compares every file against the retained cut. */
export async function verifyNormsCanvasTreeBytesV1(sourceRoot: string, trees: readonly RuntimeAssetStageTree[], artifacts: readonly RepositoryArtifactGroupMemberV1[], signal: AbortSignal): Promise<void> {
  if (!isAbsolute(sourceRoot) || resolve(sourceRoot) !== sourceRoot || !trees.length) throw Error("Canonical retained Canvas source and trees required");
  const selected = trees.filter(tree => tree.files.length);
  if (!selected.length || new Set(selected.map(tree => tree.root)).size !== selected.length) throw Error("Distinct nonempty Canvas artifact trees required");
  for (const tree of selected) {
    signal.throwIfAborted();
    if (tree.owner !== "canvas:runtime-assets" && tree.owner !== "canvas:package-assets") throw Error("Exact Canvas artifact owner required");
    const matching = artifacts.filter(artifact => artifact.path === tree.root);
    if (matching.length !== 1 || matching[0]!.owner !== tree.owner) throw Error(`Held Canvas artifact required: ${tree.root}`);
    const artifact = matching[0]!, expected = tree.files.map(file => file.name).sort();
    if (new Set(expected).size !== expected.length || JSON.stringify([...artifact.files].sort()) !== JSON.stringify(expected)) throw Error(`Canvas artifact inventory mismatch: ${tree.root}`);
    await artifact.recheck();
    for (const file of tree.files) {
      signal.throwIfAborted();
      const source = resolve(sourceRoot, file.source), inside = relative(sourceRoot, source);
      if (isAbsolute(file.source) || !inside || inside === ".." || inside.startsWith(".." + sep) || isAbsolute(inside) || file.name !== file.name.split("/").at(-1) || file.name.includes("\\")) throw Error("Canonical Canvas source mapping required");
      const product = join(artifact.path, file.name);
      if (await fileDigest(source, signal) !== await fileDigest(product, signal)) throw Error(`Canvas source-cut bytes differ: ${file.source}`);
    }
    await artifact.recheck();
  }
}
