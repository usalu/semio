/** 🔬️ Behavioural probe: for every exported `parse<Type>` of one norm folder, feeds values Ajv refuses and lists those the reader admits. Usage: node suites-reader-constraints-probe.mjs <folder of the norm> <out.json> <scratch dir>. */
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const repo = "/Users/ueli/Documents/semio";
const [folder, out, scratch] = process.argv.slice(2);
const require = createRequire(join(repo, "package.json"));
const Ajv = require("ajv").default;
const esbuild = require("esbuild");
const norm = join(repo, "✏️s/🔌️plugins/📕️norm");
const skip = new Set(["node_modules", "🧫️fixtures", "🧪️tests", "target", "🗑️generated"]);
const walk = function* (root) {
  for (const entry of readdirSync(root, { withFileTypes: true })) {
    if (entry.isDirectory()) { if (!skip.has(entry.name)) yield* walk(join(root, entry.name)); }
    else if (entry.name === "🔣️.json") yield root;
  }
};
const documents = new Map();
for (const root of [join(repo, "🧰️framework/🔨️modules"), norm])
  for (const dir of walk(root)) {
    try { const json = JSON.parse(readFileSync(join(dir, "🔣️.json"), "utf8")); if (typeof json.$id === "string") documents.set(json.$id.replace(/#$/, ""), json); } catch {}
  }

const units = [...walk(resolve(norm, folder))].filter((dir) => readdirSync(dir).includes("🟦️.ts"));
const entry = units.map((dir, i) => `import * as m${i} from ${JSON.stringify(join(dir, "🟦️.ts"))};`).join("\n") + `\nexport const modules = [${units.map((_, i) => `m${i}`)}];`;
const bundle = join(scratch, "reader-probe.bundle.mjs");
await esbuild.build({ stdin: { contents: entry, resolveDir: repo, loader: "ts" }, bundle: true, platform: "node", format: "esm", outfile: bundle, logLevel: "silent", nodePaths: [join(repo, "node_modules")], banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" } });
const { modules } = await import(pathToFileURL(bundle));

const ajv = new Ajv({ strict: false, validateSchema: false, allErrors: false, logger: false });
for (const [id, json] of documents) { const copy = { ...json }; delete copy.$schema; try { ajv.addSchema(copy, id); } catch {} }

const locate = (ref, base) => {
  const [address, pointer = ""] = ref.split("#");
  const id = address === "" ? base : address.startsWith("http") ? address : new URL(address, base).href;
  let node = documents.get(id);
  for (const part of pointer.split("/").filter(Boolean)) node = node?.[part.replaceAll("~1", "/").replaceAll("~0", "~")];
  return { node, base: id };
};
const words = ["a", "a-b", "1", "en1990", "EN 1990", "2005", "0".repeat(64), "en1990.x", "din4108", "s.norm.x", "https://a.b", "unconfirmed", "x y", "ab_c", "2026-01-01", "2026-01-01T00:00:00Z", "Office"];
const text = (schema, admitted) => {
  const pattern = schema.pattern === undefined ? null : new RegExp(schema.pattern, "u");
  return (admitted ? [...words, "a".repeat(schema.minLength ?? 1)] : ["", " ", "*", "NOT VALID!", "  ", "=."]).find((w) => (!pattern || pattern.test(w)) === admitted && (!admitted || (w.length >= (schema.minLength ?? 0) && w.length <= (schema.maxLength ?? 1e9))));
};
const number = (schema) => {
  const integral = [schema.type].flat().includes("integer");
  const step = integral ? 1 : 0.5;
  let value = 1;
  if (schema.minimum !== undefined && value < schema.minimum) value = schema.minimum;
  if (schema.exclusiveMinimum !== undefined && value <= schema.exclusiveMinimum) value = schema.exclusiveMinimum + step;
  if (schema.maximum !== undefined && value > schema.maximum) value = schema.maximum;
  if (schema.exclusiveMaximum !== undefined && value >= schema.exclusiveMaximum) value = (schema.exclusiveMaximum + (schema.exclusiveMinimum ?? schema.minimum ?? schema.exclusiveMaximum - 2)) / 2;
  return value;
};

/** 🌱️ A value of `schema` with every member present, plus the constraint sites met while building it. */
const sample = (schema, base, path, sites, choice, seen) => {
  if (!schema || schema === true) return "a";
  if (schema.$ref !== undefined) {
    const found = locate(schema.$ref, base);
    const depth = seen.filter((n) => n === found.node).length;
    return depth > 1 ? null : sample(found.node, found.base, path, sites, choice, [...seen, found.node]);
  }
  if (schema.const !== undefined) return schema.const;
  if (schema.type === "null") return null;
  if (schema.enum) return schema.enum[0];
  const branches = schema.oneOf ?? schema.anyOf;
  if (branches) {
    const real = branches.filter((b) => b.type !== "null");
    return sample(real[choice % real.length], base, path, sites, choice, seen);
  }
  if (schema.allOf) {
    const row = sample(schema.allOf[0], base, path, sites, choice, seen);
    for (const limit of schema.allOf.slice(1)) for (const [key, value] of Object.entries(limit.properties ?? {})) if (value.maxItems === 0) {
      row[key] = [];
      for (let i = sites.length - 1; i >= 0; i--) if (path.every((k, n) => sites[i].path[n] === k) && sites[i].path[path.length] === key) sites.splice(i, 1);
    }
    return row;
  }
  const type = [schema.type].flat().find((t) => t !== "null");
  const site = (keyword, value) => sites.push({ path, keyword, value });
  if (type === "number" || type === "integer") {
    if (schema.minimum !== undefined) site("minimum", schema.minimum - 1);
    if (schema.exclusiveMinimum !== undefined) site("exclusiveMinimum", schema.exclusiveMinimum);
    if (schema.maximum !== undefined) site("maximum", schema.maximum + 1);
    if (schema.exclusiveMaximum !== undefined) site("exclusiveMaximum", schema.exclusiveMaximum);
    if (type === "integer") site("integer", number(schema) + 0.5);
    return number(schema);
  }
  if (type === "boolean") return true;
  if (type === "string") {
    const bad = schema.pattern === undefined ? undefined : text(schema, false);
    if (bad !== undefined) site("pattern", bad);
    if (schema.minLength > 0) site("minLength", "a".repeat(schema.minLength - 1));
    if (schema.maxLength !== undefined) site("maxLength", "a".repeat(schema.maxLength + 1));
    return text(schema, true) ?? "a";
  }
  if (type === "array") {
    const items = [];
    for (let i = 0; i < Math.min(Math.max(schema.minItems ?? 1, 1), schema.maxItems ?? 1e9, 10000); i++) {
      const item = sample(schema.items, base, [...path, i], i === 0 ? sites : [], choice, seen);
      items.push(schema.uniqueItems && i > 0 && typeof item === "string" ? item + i : item);
    }
    if (items[0] === null) return [];
    if (schema.minItems > 0) site("minItems", items.slice(0, schema.minItems - 1));
    if (schema.maxItems !== undefined) site("maxItems", Array.from({ length: schema.maxItems + 1 }, () => items[0] ?? 1));
    if (schema.uniqueItems && items.length) site("uniqueItems", [...items, items[0]]);
    return items;
  }
  if (type === "object" || schema.properties) {
    const row = {};
    for (const [key, value] of Object.entries(schema.properties ?? {})) row[key] = sample(value, base, [...path, key], sites, choice, seen);
    if (schema.minProperties > 0) site("minProperties", {});
    return row;
  }
  return "a";
};
const put = (root, path, value) => {
  if (!path.length) return value;
  const copy = structuredClone(root);
  let node = copy;
  for (const key of path.slice(0, -1)) node = node[key];
  node[path.at(-1)] = value;
  return copy;
};

const gaps = new Map();
const tally = { units: units.length, types: 0, probed: 0, refused: 0, admitted: 0, unsampled: [] };
units.forEach((dir, index) => {
  const json = JSON.parse(readFileSync(join(dir, "🔣️.json"), "utf8"));
  const id = json.$id?.replace(/#$/, "");
  if (!id || !documents.has(id)) return;
  const bag = json.$defs ? "$defs" : "definitions";
  for (const [name, pointer, node] of [[json.title, "", json], ...Object.entries(json[bag] ?? {}).map(([n, d]) => [n, `/${bag}/${n}`, d])]) {
    const read = modules[index][`parse${name}`];
    if (typeof read !== "function") continue;
    tally.types++;
    let sampled = false, why;
    for (let choice = 0; choice < 8; choice++) {
      const sites = [];
      let value, valid;
      try {
        value = sample(node, id, [], sites, choice, [node]);
        valid = ajv.compile({ $ref: `${id}#${pointer}` });
        if (!valid(value)) { why = `Ajv: ${valid.errors[0].instancePath} ${valid.errors[0].message}`; continue; }
        read(value);
      } catch (error) { why = String(error.message).slice(0, 200); continue; }
      sampled = true;
      for (const site of sites) {
        const wrong = put(value, site.path, site.value);
        if (valid(wrong)) continue;
        tally.probed++;
        try { read(wrong); } catch { tally.refused++; continue; }
        const where = site.path.map((k) => (typeof k === "number" ? "[]" : k)).join(".");
        gaps.set(`${dir.slice(resolve(norm, folder).length + 1).replace(/.*✳️any\/?/, "")}|${name}|${where}|${site.keyword}`, true);
      }
    }
    if (!sampled) tally.unsampled.push(`${name} (${why})`);
  }
});
tally.admitted = gaps.size;
writeFileSync(out, JSON.stringify({ folder, tally, gaps: [...gaps.keys()].sort() }, null, 1));
console.log(folder, JSON.stringify({ ...tally, unsampled: tally.unsampled.length }));
