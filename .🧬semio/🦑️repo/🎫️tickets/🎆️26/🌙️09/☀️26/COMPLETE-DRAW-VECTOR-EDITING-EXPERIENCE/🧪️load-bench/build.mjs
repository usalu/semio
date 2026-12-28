/** 🏗️ Bundles the host's own plugin runtime of the trial tree for node; nothing of it is copied. */
import { build } from "/Users/ueli/Documents/semio/node_modules/rolldown/dist/index.mjs";
const here = new URL("./", import.meta.url).pathname.replaceAll(/%[0-9A-F]{2}(%[0-9A-F]{2})*/gi, decodeURIComponent);
const W = process.env.TREE ?? "/private/tmp/claude-501/s/246139639898/scratchpad/trial6072/w";
/** 🏦️ Lets one run change numbers of the host's work stock: `STOCK="operation.fuel=5000000;operation.grant.maximumItems=64"`. */
const stock = {
  name: "bench-stock",
  async load(id) {
    if (!id.endsWith("🧵️renderer-work/🔣️stock.json")) return null;
    return { moduleType: "js", code: `const stock = ${await (await import("node:fs/promises")).readFile(id, "utf8")};
for (const row of (process.env.STOCK ?? "").split(";").filter(Boolean)) {
  const [path, value] = row.split("="), keys = path.split("."), last = keys.pop(), at = keys.reduce((held, key) => held[key], stock);
  if (!(last in at)) throw Error("STOCK: no " + path);
  at[last] = typeof at[last] === "string" ? value : Number(value);
}
export default stock;` };
  },
};
/** 🖼️ Page assets the runtime never needs in the bench (bundler URL imports) become empty addresses. */
const assets = { name: "bench-assets", resolveId: (id) => (/\?(url|worker|raw)$/.test(id) ? `\0empty:${id}` : null), load: (id) => (id.startsWith("\0empty:") ? { moduleType: "js", code: 'export default "";' } : null) };
await build({ plugins: [stock, assets],  input: decodeURIComponent(new URL("./host.ts", import.meta.url).pathname), platform: "node", cwd: W, resolve: { conditionNames: ["import", "browser", "default"], modules: ["node_modules", W + "/node_modules"] }, tsconfig: W + "/tsconfig.json", moduleTypes: { ".css": "empty", ".svg": "text", ".wasm": "empty" }, define: { "import.meta.env": "{}" }, output: { file: decodeURIComponent(new URL("./🗑️generated/host.mjs", import.meta.url).pathname), format: "esm", inlineDynamicImports: true }, logLevel: "warn" });
