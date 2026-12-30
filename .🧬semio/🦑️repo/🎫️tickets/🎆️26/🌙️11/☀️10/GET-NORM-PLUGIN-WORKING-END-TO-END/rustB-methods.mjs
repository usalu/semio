/** 🪓️ Lists methods the patches removed or re-signed and the calls left in the norms: `node rustB-methods.mjs <tree> <undo-dir>… ` (`DROP=Type::name` plants a removal). */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const require = createRequire(join(resolve(import.meta.dirname, "../../../../../../.."), "package.json"));
const Parser = require("web-tree-sitter");
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));

const [ROOT, ...UNDO] = process.argv.slice(2).map((path) => resolve(path));
const DROP = (process.env.DROP ?? "").split(",");
const text = (path) => (existsSync(path) ? readFileSync(path, "utf8") : "");

function methods(code, visit) {
  const tree = parser.parse(code, undefined, { bufferSize: 1 << 24 });
  for (const block of tree.rootNode.descendantsOfType(["impl_item", "trait_item"])) {
    const isTrait = block.type === "trait_item";
    const owner = (isTrait ? block.childForFieldName("name") : block.childForFieldName("type"))?.text.replace(/<.*$/s, "").split("::").pop();
    const trait = isTrait ? null : block.childForFieldName("trait")?.text.replace(/<.*$/s, "").split("::").pop();
    for (const item of block.childForFieldName("body")?.namedChildren ?? []) {
      if (item.type !== "function_item" && item.type !== "function_signature_item") continue;
      const parameters = item.childForFieldName("parameters")?.namedChildren.filter((node) => !node.type.includes("comment") && node.type !== "attribute_item") ?? [];
      const self = parameters[0]?.type === "self_parameter";
      const typed = parameters.slice(self ? 1 : 0).map((node) => (node.childForFieldName("type") ?? node).text.replace(/\s+/g, ""));
      const returns = item.childForFieldName("return_type")?.text.replace(/\s+/g, "") ?? "";
      visit({ owner, trait, name: item.childForFieldName("name").text, self, arity: typed.length, signature: `${self ? parameters[0].text : ""}(${typed.join(",")})->${returns}`, line: item.startPosition.row + 1, isTrait });
    }
  }
  tree.delete();
}

const scope = (path) => /📕️norm\/🗿️artifacts\/([^/]+)\//.exec(path)?.[1] ?? "shared";
const changed = new Map();
for (const base of UNDO)
  for (const patch of readdirSync(base)) {
    const manifest = join(base, patch, "manifest.json");
    if (!existsSync(manifest)) continue;
    JSON.parse(text(manifest)).kept.forEach(({ path }, at) => {
      if (!path.endsWith(".rs")) return;
      const sides = [String(at), `${at}.after`].map((file) => {
        const found = new Map();
        methods(text(join(base, patch, file)), (method) => {
          const key = `${scope(path)} ${method.owner}::${method.name}`;
          found.set(key, [...(found.get(key) ?? []), method]);
        });
        return found;
      });
      for (const [key, before] of sides[0]) {
        const after = sides[1].get(key) ?? [];
        const lost = before.filter((old) => !after.some((now) => now.signature === old.signature));
        if (lost.length) changed.set(key, { scope: scope(path), owner: lost[0].owner, name: lost[0].name, isTrait: lost[0].isTrait, old: lost[0].signature, patch });
      }
    });
  }

const files = [];
function walk(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.isDirectory()) {
      if (!["target", "node_modules", "🗑️generated", "dist"].includes(entry.name) && !entry.name.startsWith(".")) walk(join(dir, entry.name));
    } else if (entry.name.endsWith(".rs")) files.push(join(dir, entry.name));
  }
}
walk(join(ROOT, "✏️s"));
walk(join(ROOT, "🧰️framework"));

const names = new Set([...changed.values()].map((entry) => entry.name));
const word = new RegExp(`\\bfn\\s+(${[...names].join("|")})\\b`);
const current = new Map();
const impls = [];
for (const file of files) {
  const code = text(file);
  if (!word.test(code)) continue;
  methods(code, (method) => {
    if (!names.has(method.name) || DROP.includes(`${method.owner}::${method.name}`)) return;
    current.set(method.name, [...(current.get(method.name) ?? []), { ...method, file, scope: scope(file) }]);
    if (method.trait && file.includes("📕️norm")) impls.push({ ...method, file });
  });
}

const open = new Map();
for (const [key, entry] of changed) {
  const now = (current.get(entry.name) ?? []).filter((method) => method.owner === entry.owner && method.scope === entry.scope);
  if (now.some((method) => method.signature === entry.old)) continue;
  open.set(key, { ...entry, now });
}
console.error(`${changed.size} methods changed by the patches, ${open.size} not back as before`);
for (const [key, entry] of open) console.error(` ${key} ${entry.now.length ? "re-signed " + entry.old + " => " + entry.now.map((method) => method.signature).join(" | ") : "removed " + entry.old} [${entry.patch}]`);

const byName = new Map();
for (const [key, entry] of open) byName.set(entry.name, [...(byName.get(entry.name) ?? []), { key, ...entry }]);
const call = byName.size ? new RegExp(`(\\.|::)\\s*(${[...byName.keys()].join("|")})\\b`) : null;
const norm = join(ROOT, "✏️s/🔌️plugins/📕️norm");
const short = (file) => file.replace(norm + "/", "").replace(ROOT + "/", "");
for (const file of files.filter((file) => file.startsWith(norm))) {
  const code = text(file);
  if (!call?.test(code)) continue;
  const lines = code.split("\n");
  const tree = parser.parse(code, undefined, { bufferSize: 1 << 24 });
  const sites = [];
  for (const node of tree.rootNode.descendantsOfType("call_expression")) {
    let head = node.childForFieldName("function");
    if (head.type === "generic_function") head = head.childForFieldName("function");
    const dotted = head.type === "field_expression";
    const name = (dotted ? head.childForFieldName("field") : head.childForFieldName?.("name"))?.text;
    if (!byName.has(name) || (!dotted && head.type !== "scoped_identifier")) continue;
    const given = node.childForFieldName("arguments").namedChildren.filter((child) => !child.type.includes("comment") && child.type !== "attribute_item").length;
    sites.push({ name, dotted, given, receiver: (dotted ? head.childForFieldName("value") : head.childForFieldName("path"))?.text ?? "", at: (dotted ? head.childForFieldName("field") : head).startPosition.row });
  }
  for (const node of tree.rootNode.descendantsOfType("token_tree"))
    if (node.parent?.type === "macro_invocation")
      for (const found of node.text.matchAll(new RegExp(`([A-Za-z_][A-Za-z0-9_]*)\\s*(\\.|::)\\s*(${[...byName.keys()].join("|")})\\s*\\(`, "g")))
        sites.push({ name: found[3], dotted: found[2] === ".", given: null, receiver: found[1], at: node.startPosition.row + node.text.slice(0, found.index).split("\n").length - 1 });
  tree.delete();
  for (const site of sites) {
    for (const entry of byName.get(site.name)) {
      if (entry.scope !== "shared" && entry.scope !== scope(file)) continue;
      if (!site.dotted && /^[A-Z]/.test(site.receiver.split("::").pop()) && site.receiver.split("::").pop() !== entry.owner && !(site.receiver === "Self")) continue;
      const given = site.given === null ? null : site.given;
      const fits = (method) => given === null || (site.dotted ? method.self && method.arity === given : method.arity + (method.self ? 1 : 0) === given);
      if (entry.now.some(fits)) continue;
      const others = (current.get(site.name) ?? []).filter((method) => method.owner !== entry.owner && (method.scope === "shared" || method.scope === scope(file)) && fits(method));
      const sure = others.length ? "maybe" : "SURE";
      console.log(`${sure} ${entry.key} ${short(file)}:${site.at + 1} ${lines[site.at].trim().slice(0, 140)}${others.length ? ` {also ${[...new Set(others.map((method) => method.owner))].slice(0, 5).join(",")}}` : ""}`);
    }
  }
}
for (const method of impls)
  for (const entry of byName.get(method.name) ?? [])
    if (entry.isTrait && entry.owner === method.trait && (entry.scope === "shared" || entry.scope === scope(method.file)) && !entry.now.some((now) => now.signature.replace(/Self::/g, "") === method.signature.replace(/Self::/g, "")))
      console.log(`impl ${entry.key} ${short(method.file)}:${method.line} ${method.signature} trait now ${entry.now.map((now) => now.signature).join(" | ") || "without it"}`);
