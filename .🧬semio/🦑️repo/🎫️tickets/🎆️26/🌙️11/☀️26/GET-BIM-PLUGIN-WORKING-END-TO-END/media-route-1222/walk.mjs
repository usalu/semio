/** 🕸️ Follows every import of the dev playground entry with esbuild (nothing written) and reports missing files and names. Run from anywhere with node; SEMIO_WALK_ROOT walks a source snapshot instead. */
import { createRequire } from "node:module";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { withMissingExports } from "./missing-exports.mjs";
import { pinnedPath } from "./pin-snapshot.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const live = here.slice(0, here.indexOf("/.🧬semio/"));
const root = process.env.SEMIO_WALK_ROOT ?? live;
const esbuild = createRequire(join(live, "package.json"))("esbuild");
const ui = join(root, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react");
const dev = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const standIns = [
  [join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts"), "route.ts"],
  [join(root, "🧰️framework/🔨️modules/🔲️pixels/🖊️pressure/🟦️.ts"), "pressure.ts"],
];
const aliases = {
  "@semio-tech/ui-react/test": join(ui, "🖌️render/🟦️.ts"),
  "@semio-tech/ui-react/runtime": join(ui, "🎠️runtime/🟦️.ts"),
  "@semio-tech/ui-react": join(ui, "📦️packages/🟦️typescript/🟦️.tsx"),
  "@semio-tech/assets": join(root, "🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🟦️.ts"),
};
const elements = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
const vite = readFileSync(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts"), "utf8");
for (const [, pattern, path] of vite.matchAll(/find: \/\^(@semio-tech[^$]*)\$\/u, replacement: path\.resolve\(repoRoot, "([^"]+)"/g)) {
  const name = pattern.replaceAll("\\/", "/");
  const target = join(root, path);
  if (existsSync(target) && /\.[cm]?[tj]sx?$/.test(target)) aliases[name] = target;
}
const bare = new Set();
const playground = {
  name: "playground",
  setup(build) {
    build.onLoad({ filter: /(built-node-stores|agent-replacement-guard)\/🟦️\.ts$/, namespace: "file" }, (args) => {
      const patched = process.argv.includes("--hook") ? withMissingExports(args.path, readFileSync(args.path, "utf8")) : null;
      if (!patched) return undefined;
      console.log("ADDED", patched.added.join(", "), "to", args.path.slice(root.length + 1));
      return { contents: patched.code, loader: "ts" };
    });
    build.onLoad({ filter: /.*/, namespace: "missing" }, () => ({ contents: "module.exports = {};", loader: "js" }));
    build.onResolve({ filter: /.*/ }, async (args) => {
      if (args.pluginData === "inner") return undefined;
      if (args.path.startsWith("virtual:") || args.path.startsWith("/@") || args.path.includes("?") || args.path.startsWith("node:")) return { path: args.path, external: true };
      if (aliases[args.path]) return { path: aliases[args.path] };
      const standIn = args.path.startsWith(".") && standIns.find(([missing]) => resolve(args.resolveDir, args.path) === missing && !existsSync(missing));
      if (standIn) { console.log("STAND-IN", standIn[1], "for", standIn[0].slice(root.length + 1)); return { path: join(here, standIn[1]) }; }
      if (args.path.startsWith(".") || args.path.startsWith("/")) {
        const target = resolve(args.resolveDir, args.path);
        if (existsSync(target) || [".ts", ".tsx", ".js", ".mjs", ".json"].some((extension) => existsSync(target + extension))) return undefined;
        console.log("MISSING FILE", target.slice(root.length + 1), "<-", args.importer.slice(root.length + 1));
        return { path: target, namespace: "missing" };
      }
      const found = await build.resolve(args.path, { kind: args.kind, resolveDir: args.resolveDir, pluginData: "inner" });
      const pinned = process.argv.includes("--pin") && found.errors.length === 0 && !found.external ? pinnedPath(root, args.importer, found.path) : null;
      if (pinned) return { ...found, path: pinned, pluginData: undefined };
      if (args.path.startsWith("@semio-tech/") && found.errors.length === 0) return found;
      if (found.errors.length > 0) bare.add(`${args.path} <- ${args.importer.slice(root.length)}`);
      return { path: args.path, external: true };
    });
  },
};
const entries = new Set([join(dev, "🚀️entry/🟦️.ts")]);
const bundle = () => esbuild.build({
  entryPoints: [...entries],
  bundle: true, write: false, metafile: true, outdir: "/nowhere", format: "esm", splitting: true, platform: "browser", jsx: "automatic", logLevel: "silent", logLimit: 0,
  plugins: [playground],
  loader: { ".css": "empty", ".svg": "empty", ".png": "empty", ".wasm": "empty", ".woff2": "empty", ".ttf": "empty", ".html": "empty", ".md": "empty", ".wgsl": "empty", ".glb": "empty", ".jpg": "empty" },
  define: { "import.meta.vitest": "undefined" },
}).catch((error) => error);
let result = await bundle();
for (let grown = true; grown && result.metafile; ) {
  grown = false;
  for (const input of Object.keys(result.metafile.inputs)) {
    const file = resolve(process.cwd(), input);
    if (!/\.[cm]?[tj]sx?$/.test(file) || !existsSync(file) || file.includes("/node_modules/")) continue;
    for (const [, specifier] of readFileSync(file, "utf8").matchAll(/new (?:Shared)?Worker\(\s*new URL\(\s*["'](\.[^"']+)["']|["'](\.[^"'?]+)\?(?:shared)?worker/g).map((match) => [match[0], match[1] ?? match[2]])) {
      const target = resolve(dirname(file), specifier);
      if (!entries.has(target) && existsSync(target)) { entries.add(target); grown = true; console.log("WORKER ENTRY", target.slice(root.length + 1)); }
    }
  }
  if (grown) result = await bundle();
}
const report = (label, messages) => messages?.forEach((message) => console.log(label, message.text, "@", message.location ? `${message.location.file}:${message.location.line}` : "?"));
report("ERROR", result.errors);
report("WARN", result.warnings?.filter((message) => /import|export/.test(message.text)));
for (const entry of bare) console.log("UNRESOLVED PACKAGE", entry);
const outside = Object.keys(result.metafile?.inputs ?? {}).map((input) => resolve(process.cwd(), input)).filter((file) => root !== live && file.startsWith(live + "/") && !file.includes("/node_modules/") && !file.startsWith(here));
const inside = (file) => !(file.startsWith(live + "/") && !file.startsWith(here));
for (const [input, { imports }] of Object.entries(result.metafile?.inputs ?? {})) {
  const importer = resolve(process.cwd(), input);
  if (root === live || !inside(importer)) continue;
  for (const edge of imports) if (edge.path && !edge.external && outside.includes(resolve(process.cwd(), edge.path))) console.log("LIVE EDGE", edge.original ?? edge.path, "<-", importer.slice(root.length + 1));
}
console.log("live source modules", outside.length);
console.log("modules", Object.keys(result.metafile?.inputs ?? {}).length, "errors", result.errors?.length ?? "unknown");
if (!result.metafile || result.errors.length > 0) process.exitCode = 1;
