import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dirname, "🗑️generated");
const sha = (data: string | Buffer) => createHash("sha256").update(data).digest("hex");
const pw = JSON.parse(readFileSync(join(root, "pw/stage.json"), "utf8"));
const q8 = JSON.parse(readFileSync(join(root, "q8/stage.json"), "utf8"));
const path = Object.keys(pw.blobs).find((p) => p.includes("actor-loading-and-replies"))!;
const live = readFileSync(path, "utf8");
assert.equal(sha(live), "2014daafb3080df3cc536b651de48bb19bc3b25f5537e8fa89b9692132fba0e1");
const importLine = live.split("\n").find((s) => s.startsWith("import { nativeShardCoreScopeV1,"))!;
const oldRoute = '  const nativeRoute = typeof self.__semioRoutes === "function" && self.__semioRoutes(address);';
const newRoute = live.slice(live.indexOf("  const publication = (${nativeShardCoreScopeV1.toString()})"), live.indexOf("\n  const packed = nativeRoute"));
assert(importLine && newRoute.includes("address.origin === publication.origin") && newRoute.includes("address.pathname.startsWith(publication.pathname)"));
const removeScope = (text: string) => text.replace(importLine + "\n", "").replace(newRoute, oldRoute);
assert.equal(sha(removeScope(live)), "432aea649107fe0d7bb4ab6b926b2d849f6ec1bcb0a4d01b31701f597989587a");
const addScope = (text: string) => {
  assert.equal(text.split(oldRoute).length, 2);
  const marker = 'import { fetchPublishedCoreResponseV1 }';
  assert.equal(text.split(marker).length, 2);
  const result = text.replace(marker, importLine + "\n" + marker).replace(oldRoute, newRoute);
  assert.equal(removeScope(result), text);
  return result;
};
const sources = [
  ["r", readFileSync(join(root, "pw/base", pw.bases[path]), "utf8"), pw.bases[path]],
  ["pw", readFileSync(join(root, "pw/blob", pw.blobs[path]), "utf8"), pw.blobs[path]],
  ["q8", readFileSync(join(root, "q8/blob", q8.blobs[path]), "utf8"), q8.blobs[path]],
  ["runtime", readFileSync(join(root, "q8-source-runtime/blob/182c1419f9d5d75b96ce585f14fdb0d9a9412b250af98240526c12d615b37001"), "utf8"), "182c1419f9d5d75b96ce585f14fdb0d9a9412b250af98240526c12d615b37001"],
] as const;
const out = join(root, "native-scope-projection");
mkdirSync(join(out, "blob"), { recursive: true });
const entries = sources.map(([label, source, pin]) => {
  assert.equal(sha(source), pin);
  const bytes = addScope(source), after = sha(bytes);
  writeFileSync(join(out, "blob", after), bytes, { flag: "wx" });
  return { label, source: pin, after };
});
writeFileSync(join(out, "manifest.json"), JSON.stringify({ path, live: sha(live), entries }, null, 2) + "\n", { flag: "wx" });
console.log(JSON.stringify({ entries, manifest: sha(readFileSync(join(out, "manifest.json"))) }, null, 2));
