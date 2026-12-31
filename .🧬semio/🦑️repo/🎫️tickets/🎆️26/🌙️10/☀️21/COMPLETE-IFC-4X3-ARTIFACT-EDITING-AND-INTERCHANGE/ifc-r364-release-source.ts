/** 🧰 Supplies the exact R364 overlay before or after its ordinary source lands. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import postimages from "./ifc-r364-source-postimages.json";

const digest = (text: string) => createHash("sha256").update(text).digest("hex");
const entries = postimages.map(entry => ({ ...entry, path: resolve(entry.file) }));
const app = entries.find(entry => entry.file.endsWith("/app.ts"))!;

/** 🔒 Admits installed source only when every companion postimage is exact. */
export async function readR364ReleaseSource(
  read: (path: string, encoding: "utf8") => string = readFileSync,
): Promise<Map<string, string>> {
  const ordinaryApp = read(app.path, "utf8");
  const installed = digest(ordinaryApp) === app.after;
  const overlay = installed ? undefined : (await import("./ifc-standalone-r364-portable.ts")).updates;
  return new Map(entries.map(({ path, after, bytes }) => {
    const source = installed ? (path === app.path ? ordinaryApp : read(path, "utf8")) : overlay!.get(path);
    assert.ok(source !== undefined, path);
    assert.equal(digest(source), after, "R364 installed source postimage: " + path);
    assert.equal(Buffer.byteLength(source), bytes, path);
    return [path, source];
  }));
}
