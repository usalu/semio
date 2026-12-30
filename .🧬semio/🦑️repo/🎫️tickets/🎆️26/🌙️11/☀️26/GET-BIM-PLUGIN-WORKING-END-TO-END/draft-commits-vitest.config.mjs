import { existsSync, readFileSync, realpathSync, statSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { mergeConfig } from "vitest/config";

const LIVE = "/Users/ueli/Documents/semio";
const NEXT = "/Users/ueli/.sbct/next";
const base = (await import(`${LIVE}/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`)).default;
const next = (path) => (path.startsWith(`${LIVE}/🧰️framework/`) ? NEXT + path.slice(LIVE.length) : null);
const file = (path) => path !== null && existsSync(path) && statSync(path).isFile();
function exported(source) {
  const [scope, name, ...rest] = source.split("/");
  const installed = `${LIVE}/node_modules/${scope}/${name}`;
  if (scope !== "@semio-tech" || !existsSync(installed)) return null;
  const dir = realpathSync(installed);
  const manifest = next(`${dir}/package.json`);
  if (!file(manifest)) return null;
  const exports = JSON.parse(readFileSync(manifest, "utf8")).exports ?? {};
  const wanted = rest.length ? `./${rest.join("/")}` : ".";
  const pick = (entry) => (typeof entry === "string" || !entry ? entry : pick(entry.browser ?? entry.import ?? entry.default ?? entry.types));
  let target = pick(typeof exports === "string" ? exports : exports[wanted]);
  if (!target) {
    for (const [pattern, entry] of Object.entries(exports)) {
      const [head, tail] = pattern.split("*");
      if (tail !== undefined && wanted.startsWith(head) && wanted.endsWith(tail)) target = pick(entry)?.replace("*", wanted.slice(head.length, wanted.length - tail.length));
    }
  }
  if (!target) return null;
  const path = resolve(dir, target);
  return file(next(path)) || file(path) ? path : null;
}
const SUITES = ["🧪️number-keyboard-law", "🧪️text-keyboard-law", "🧪️input-kinds"];
function focused(text) {
  const at = text.indexOf("if (import.meta.vitest) {");
  const calls = [...text.slice(at).matchAll(/const \{ (\w+)(?:: (\w+))? \} = await import\("\.\/🧪️tests\/([^/]+)\/🟦️\.tsx"\);\s*await \w+\(import\.meta\.vitest,[^\n]*/g)].filter((call) => SUITES.includes(call[3]));
  return `${text.slice(0, at)}if (import.meta.vitest) {\n${calls.map((call) => call[0]).join("\n")}\n}\n`;
}
const overlay = {
  name: "next-tree-overlay",
  enforce: "pre",
  resolveId(source, importer) {
    if (source.startsWith("@semio-tech/")) return exported(source);
    if (!importer || !source.startsWith(".")) return null;
    const path = resolve(dirname(importer.split("?")[0]), source);
    return !file(path) && file(next(path)) ? path : null;
  },
  load(id) {
    const path = id.split("?")[0];
    const other = next(path);
    if (!file(other) || !/\.(tsx?|json)$/.test(path)) return null;
    const text = readFileSync(other, "utf8");
    return path.endsWith("🗣️Interpreter/🟦️.tsx") ? focused(text) : text;
  },
};
const config = mergeConfig(typeof base === "function" ? await base({ mode: "test", command: "serve" }) : base, { plugins: [overlay], server: { fs: { allow: [LIVE, NEXT] } } });
const suite = `${LIVE}/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx`;
config.test.include = [];
config.test.includeSource = [suite];
config.test.testNamePattern = undefined;
export default config;
