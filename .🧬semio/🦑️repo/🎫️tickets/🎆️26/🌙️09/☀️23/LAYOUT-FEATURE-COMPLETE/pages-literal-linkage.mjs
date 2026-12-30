/** 🔗️ Resolves the installed package's literal module and stylesheet URLs with independent parsers. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { init, parse as parseModule } from "es-module-lexer";
import postcss from "postcss";
import parseValue from "postcss-value-parser";

const root = resolve(process.argv[2]);
const receipt = JSON.parse(await readFile(join(root, ".semio-site.json"), "utf8"));
const paths = new Set(receipt.files.map(row => row.path));
const origin = new URL("https://site.test");
const missing = [];
const otherModuleSpecifiers = new Set();
const externalStyles = new Set();
let modules = 0, stylesheets = 0, moduleRoutes = 0, styleRoutes = 0, computedImports = 0;
const base = path => new URL("/" + path.split("/").map(encodeURIComponent).join("/"), origin);

function local(source, specifier, kind) {
  const resolved = new URL(specifier, base(source));
  if (resolved.origin !== origin.origin) {
    if (kind === "style" && resolved.protocol !== "data:") externalStyles.add(specifier);
    return;
  }
  if (kind === "module") moduleRoutes++;
  else styleRoutes++;
  const path = decodeURIComponent(resolved.pathname.slice(1));
  if (!paths.has(path)) missing.push({ source, specifier, path });
}

await init;
for (const path of paths) {
  if (/\.m?js$/u.test(path)) {
    modules++;
    const [imports] = parseModule(await readFile(join(root, path), "utf8"), path);
    for (const item of imports) {
      if (item.d === -2) continue;
      if (item.n === undefined) {
        computedImports++;
        continue;
      }
      if (/^(?:\.{1,2}\/|\/)/u.test(item.n)) local(path, item.n, "module");
      else otherModuleSpecifiers.add(item.n);
    }
  } else if (path.endsWith(".css")) {
    stylesheets++;
    const css = postcss.parse(await readFile(join(root, path), "utf8"), { from: path });
    css.walkDecls(({ value }) => {
      parseValue(value).walk(node => {
        if (node.type !== "function" || node.value.toLowerCase() !== "url") return;
        const value = node.nodes[0]?.value;
        if (value && !value.startsWith("#")) local(path, value, "style");
      });
    });
    css.walkAtRules("import", rule => {
      const first = parseValue(rule.params).nodes[0];
      const url = first?.type === "function" ? first.nodes[0]?.value : first?.value;
      if (url) local(path, url, "style");
    });
  }
}
console.log(JSON.stringify({ modules, stylesheets, moduleRoutes, styleRoutes, computedImports, otherModuleSpecifiers: [...otherModuleSpecifiers].sort(), externalStyles: [...externalStyles].sort(), missing }));
assert.deepEqual(missing, [], "Every local literal reference resolves inside the delivered package");
