/** 🧩 Composes the independently verified IFC viewport and native scalar changes. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, lstatSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { updates as earlierLogical } from "./ifc-earlier-logical-overlay.ts";
import { axisUpdates } from "./ifc-axis-viewport-portable.ts";
import { applyNumericPasteGuard } from "./ifc-numeric-paste-overlay.ts";

const artifact = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc";
const prototype = resolve(artifact, "🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app = join(prototype, "app.ts"), html = join(prototype, "index.html"), build = join(prototype, "build.ts");
export const scope = "ifc-standalone-native-logical-and-reference-axes";
export const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(app)), "2549ab3a78b5810022f834229d1a6537838d873af5d99e445aea670aa276de22");
export const updates = earlierLogical();
for(const [path,body] of axisUpdates()) {
  assert.ok(!updates.has(path));
  updates.set(path, path===app ? applyNumericPasteGuard(body) : body);
}
export const plan = [...updates].map(([path, body]) => ({
  file: relative(process.cwd(), path).split("\\").join("/"),
  before: lstatSync(path,{throwIfNoEntry:false}) ? hash(readFileSync(path)) : null,
  after: hash(body), bytes: Buffer.byteLength(body),
}));
