import fs from "node:fs";

const ticket = import.meta.dirname, generated = ticket + "/🗑️generated";
const sha = value => Bun.SHA256.hash(value, "hex");
const directory = "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/";
const host = directory + "🟦️.tsx";
const anchor = JSON.parse(fs.readFileSync(generated + "/ame-source.json", "utf8"));
if (anchor.sourceCut !== "11ee309f406c95cbf112c7ba8ec810dcac07810c88033397afe5377387a3c7d0") throw Error("Unexpected cache-layer parent");
const parent = fs.readFileSync(anchor.snapshot + "/" + host, "utf8");
const live = fs.readFileSync(host, "utf8");
if (sha(parent) !== "64e6fae6c88eb729fc376b8eb9c04ccf165cdc42d46291c439cdbf03c802132a" ||
    sha(live) !== "9130030ababfef757e14f5ed6cb8db90b4a4424e7c5860a69a002dbd4ed7a2f2") throw Error("Unexpected cache-layer host port");
const slices = directory + "🖋️drawing/⏱️slices/🟦️.ts";
for (const path of [slices, anchor.snapshot + "/" + slices]) {
  if (sha(fs.readFileSync(path)) !== "adcee4e359991a3b94372054ce2ddb2306fc741818c94501f5a1f8ff1435cd43") throw Error("Unexpected cache estimator slice implementation");
}

const unique = (source, marker) => {
  if (source.split(marker).length !== 2) throw Error("Cache splice does not match exactly once: " + marker);
  return source.indexOf(marker);
};
const between = (source, first, last) => {
  const start = unique(source, first), end = unique(source, last);
  if (end <= start) throw Error("Cache splice anchors moved");
  return source.slice(start, end);
};
const replace = (source, old, updated) => {
  const at = unique(source, old);
  return source.slice(0, at) + updated + source.slice(at + old.length);
};
const load = "function loadGlbGroup(url: string): IconGlbLoad";
const owner = "type IconGlbLoad = {";
const nextMap = "const ICON_RENDER_BREP =";
const retries = "const GLB_RETRY_DELAYS_MS = [200, 800] as const;";
const parsed = "    return root;\n  } catch (error) {";
let result = [
  'import { DecodedModelCache } from "./📦️model-cache/🟦️.ts";',
  'import { estimateModelBytes } from "./📦️model-cache/🧊️estimate/🟦️.ts";',
  'import { Slices } from "./🖋️drawing/⏱️slices/🟦️.ts";',
  parent,
].join("\n");
result = replace(result, retries, retries + "\nconst GLB_CACHE_MODELS = 64;\nconst GLB_CACHE_BYTES = 128 * 1024 * 1024;");
result = replace(result, between(parent, owner, nextMap), between(live, owner, nextMap));
result = replace(result, parsed, [
  "    const authoredBytes = bytes.byteLength + url.length * 2;",
  "    const decodedBytes = await estimateModelBytes([root], Math.max(GLB_CACHE_BYTES - authoredBytes, 0), new Slices(signal));",
  "    signal.throwIfAborted();",
  "    ICON_RENDER_GLB_BYTES.set(root, authoredBytes + decodedBytes);",
  parsed,
].join("\n"));
result = replace(result, between(parent, load, "function applyIconMaterial("), between(live, load, "/** 🎨️ Applies a shot's finish"));
new Bun.Transpiler({ loader: "tsx" }).transformSync(result);

const additions = [
  ["📦️model-cache/🟦️.ts", "746aa92069508a09c8eee44e3160289f1224c954bbe9cf33d33b68e6ae2941db"],
  ["📦️model-cache/🧊️estimate/🟦️.ts", "40cbf0411a34a88ed2b6a178d28257f6353fa5d5c101e80600d1bf8c8c2ab1cd"],
];
const sources = [[host, sha(parent), result]];
for (const [relative, expected] of additions) {
  const path = directory + relative, bytes = fs.readFileSync(path);
  if (sha(bytes) !== expected || fs.existsSync(anchor.snapshot + "/" + path)) throw Error("Unexpected cache module preimage: " + path);
  sources.push([path, null, bytes]);
}
const rows = sources.map(([path, before, bytes]) => {
  const after = sha(bytes), object = generated + "/sheet-objects/" + after;
  if (!fs.existsSync(object)) fs.writeFileSync(object, bytes, { flag: "wx" });
  if (sha(fs.readFileSync(object)) !== after) throw Error("Cache object digest differs");
  return { path, stage: "host", source: "object", before, after };
});
const fragment = JSON.stringify(rows, null, 2) + "\n";
fs.writeFileSync(ticket + "/bim-icon-cache-layer-0735.json", fragment, { flag: "wx" });
console.log(JSON.stringify({ digest: sha(fragment), rows }));
