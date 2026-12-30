import {createHash} from "node:crypto";
import {closeSync, lstatSync, openSync, readFileSync, readdirSync, readSync} from "node:fs";
import {join} from "node:path";
import {BUNDLES, TREES} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/release.mjs";

function fileDigest(path: string, buffer: Buffer): string {
  const digest = createHash("sha256");
  const file = openSync(path, "r");
  try {
    for (let count = readSync(file, buffer); count > 0; count = readSync(file, buffer)) {
      digest.update(buffer.subarray(0, count));
    }
  } finally { closeSync(file); }
  return digest.digest("hex");
}

function entries(path: string): string[] {
  return readdirSync(path).filter(name => name !== ".DS_Store").sort();
}

function assertSameNode(previous: string, candidate: string, path: string, buffer: Buffer): void {
  const old = join(previous, path), next = join(candidate, path);
  const oldInfo = lstatSync(old, {throwIfNoEntry: false}), nextInfo = lstatSync(next, {throwIfNoEntry: false});
  if (oldInfo?.isDirectory() && nextInfo?.isDirectory()) {
    const oldNames = entries(old), nextNames = entries(next);
    if (oldNames.length === nextNames.length && oldNames.every((name, index) => name === nextNames[index])) {
      for (const name of oldNames) assertSameNode(previous, candidate, join(path, name), buffer);
      return;
    }
  }
  if (oldInfo?.isFile() && nextInfo?.isFile() && oldInfo.size === nextInfo.size &&
      fileDigest(old, buffer) === fileDigest(next, buffer)) return;
  throw Error(`Retained release tree differs at ${path}`);
}

/** 🪵️ Requires a byte-identical copy of each served predecessor tree in the candidate. */
export function assertRetainedReleaseTrees(previous: string, candidate: string): void {
  const roots: readonly string[] = [BUNDLES, ...TREES];
  const {trees} = JSON.parse(readFileSync(join(previous, "release.json"), "utf8")) as {trees: unknown};
  if (!Array.isArray(trees) || !trees.length || new Set(trees).size !== trees.length) throw Error("Invalid predecessor release trees");
  const buffer = Buffer.allocUnsafe(64 * 1024);
  for (const tree of trees) {
    if (typeof tree !== "string" || !tree.startsWith("/") || !tree.endsWith("/") ||
        !roots.includes(tree.slice(1, -18)) || !/^[0-9a-f]{16}$/u.test(tree.slice(-17, -1))) {
      throw Error("Invalid predecessor release tree");
    }
    const path = tree.slice(1, -1);
    if (!lstatSync(join(previous, path), {throwIfNoEntry: false})?.isDirectory()) throw Error(`Invalid predecessor release tree ${tree}`);
    assertSameNode(previous, candidate, path, buffer);
  }
}
