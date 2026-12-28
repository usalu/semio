/** 🚀️ Starts the shell in English and German and one map story in the repo's own Chromium, headless, and fails when a page faults or a shell stays empty. A bundle that builds says nothing about this: on 27 December live bundled for 50 minutes while the shell crashed at its start.
 *
 * usage: bun shell-start-check.ts [<stage>]
 *
 * Without a stage it reads live, with one the files of `~/.local/share/semio/<stage>/tree` lie over live, the `exports` of its package files included. Everything stays in memory; the browser gets a fresh profile and a free port of 127.0.0.1. Exit 0: started, 1: a fault or an empty shell, 2: no bundle.
 * @see https://playwright.dev/docs/api/class-browsertype#browser-type-launch */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
process.chdir(root);
const renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer";
const engine = join(root, renderer, readdirSync(renderer).find((name) => name.endsWith("engine"))!);
const stage = process.argv[2] === undefined ? undefined : join(homedir(), ".local/share/semio", process.argv[2]);
const staged = stage === undefined ? [] : Object.keys(JSON.parse(readFileSync(join(stage, "stage.json"), "utf8")).bases);
const oracle = join(engine, "🧪️tests/🪆️embedded-browser/⚛️oracle/🟦️.tsx");
const story = join(engine, "🧱️elements/🧭️TiledMapHost/📖️stories/🧪️.story.tsx");
const entry = `import React from "react";
import { createRoot } from "react-dom/client";
import { mountEmbeddedReactOracle } from ${JSON.stringify(oracle)};
import meta, * as stories from ${JSON.stringify(story)};
const faults: string[] = []; (window as any).faults = faults;
addEventListener("error", (event) => faults.push("error " + ((event as ErrorEvent).error?.stack ?? (event as ErrorEvent).message)));
addEventListener("unhandledrejection", (event) => faults.push("rejection " + (event.reason?.stack ?? event.reason)));
try {
  for (const [rootId, locale] of [["shell-a", "en"], ["shell-b", "de"]]) await (mountEmbeddedReactOracle as any)({ catalog: { version: 1, targets: [], hosts: [], playgrounds: [] }, rootId, plugin: "", plugins: [], locale, suppressAutoIntroduction: true, sessionFactoryModules: [] });
  const name = Object.keys(stories).find((key) => key !== "default")!, shown = (stories as any)[name], View = shown.component ?? (meta as any).component;
  createRoot(document.getElementById("map")!).render(<View {...(meta as any).args} {...shown.args} />);
} catch (error) { faults.push("mount " + ((error as Error).stack ?? error)); }
(window as any).mounted = true;`;
const page = `<!doctype html><html lang="en"><meta charset="utf-8"><title>shell start</title><style>html,body{margin:0;height:100%}div{position:relative;height:33vh;overflow:auto}</style><div id="map"></div><div id="shell-a"></div><div id="shell-b"></div><script type="module" src="/shell.js"></script></html>`;

const files = { ".wasm": "file", ".svg": "file", ".png": "file", ".glb": "file", ".woff2": "file", ".css": "file" } as const;
const built = await Bun.build({
  entrypoints: ["shell-start-entry.tsx"], target: "browser", splitting: false, throw: false, loader: files,
  naming: { entry: "shell.js", asset: "a-[hash].[ext]", chunk: "c-[hash].js" },
  define: { "process.env.NODE_ENV": '"development"', "import.meta.env": "({})" },
  plugins: [{ name: "shell-start", setup(build) {
    build.onResolve({ filter: /shell-start-entry\.tsx$/ }, () => ({ path: join(engine, "🧱️elements/shell-start-entry.tsx"), namespace: "entry" }));
    build.onLoad({ filter: /.*/, namespace: "entry" }, () => ({ contents: entry, loader: "tsx" }));
    build.onResolve({ filter: /./, namespace: "entry" }, ({ path }) => ({ path: path.startsWith("/") ? path : Bun.resolveSync(path, join(engine, "🧱️elements")) }));
    build.onResolve({ filter: /\?(raw|url|worker|inline)/ }, ({ path, importer }) => {
      const [file, kind] = path.split("?") as [string, string];
      return { path: `${file.startsWith(".") ? resolve(dirname(importer), file) : Bun.resolveSync(file, dirname(importer))}?${kind}`, namespace: "suffix" };
    });
    build.onLoad({ filter: /.*/, namespace: "suffix" }, ({ path }) => {
      const [file, kind] = path.split("?") as [string, string];
      return { contents: `export default ${JSON.stringify(kind === "raw" ? readFileSync(file, "utf8") : `about:blank#${kind}`)}`, loader: "js" };
    });
    build.onResolve({ filter: /^node:url$/ }, () => ({ path: "node-url", namespace: "stub" }));
    build.onLoad({ filter: /.*/, namespace: "stub" }, () => ({ contents: "export const fileURLToPath=u=>new URL(u).pathname,pathToFileURL=p=>new URL(p,'file:///');export default {fileURLToPath,pathToFileURL}", loader: "js" }));
    const code = new Set(staged.filter((path) => /\.tsx?$/u.test(path)));
    const added = new Set([...code].filter((path) => !existsSync(join(root, path))));
    if (added.size > 0) build.onResolve({ filter: /^\.{1,2}\// }, ({ path, importer }) => {
      const target = resolve(dirname(importer), path);
      return added.has(relative(root, target)) ? { path: target } : undefined;
    });
    const parts = new Map(staged.filter((path) => path.endsWith("/package.json")).flatMap((path) => {
      const { name, exports = {} } = JSON.parse(readFileSync(join(stage!, "tree", path), "utf8")) as { name: string; exports?: Record<string, unknown> };
      return Object.entries(exports).filter((row): row is [string, string] => typeof row[1] === "string" && !row[0].includes("*")).map(([part, file]) => [name + part.slice(1), join(root, dirname(path), file)] as const);
    }));
    if (parts.size > 0) build.onResolve({ filter: /^@/ }, ({ path }) => parts.has(path) ? { path: parts.get(path)! } : undefined);
    if (code.size > 0) build.onLoad({ filter: /\.tsx?$/ }, ({ path }) => {
      const own = relative(root, path), loader = path.endsWith("x") ? "tsx" as const : "ts" as const;
      return { contents: readFileSync(code.has(own) ? join(stage!, "tree", own) : path, "utf8"), loader };
    });
  } }],
});
if (!built.success) {
  console.log("NO BUNDLE");
  for (const log of built.logs.filter((entry) => entry.level === "error").slice(0, 12)) console.log(String(log.message).slice(0, 240), "<-", relative(root, resolve("/", log.position?.file ?? "")));
  process.exit(2);
}

const served = new Map(built.outputs.map((output) => [`/${output.path.replace(/^\.?\//u, "")}`, output]));
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  const { pathname } = new URL(request.url), output = served.get(pathname);
  return pathname === "/" ? new Response(page, { headers: { "content-type": "text/html; charset=utf-8" } }) : output ? new Response(output) : new Response("", { status: 404 });
} });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(root);
const { chromium } = await import("playwright-core");
if (!existsSync(chromium.executablePath())) { console.log("NO BROWSER", chromium.executablePath()); process.exit(3); }
const browser = await chromium.launch({ headless: true });
try {
  const tab = await browser.newPage();
  await tab.goto(server.url.href);
  await tab.waitForFunction(() => (window as any).mounted === true || (window as any).faults?.length > 0, undefined, { timeout: 45_000 }).catch(() => undefined);
  await tab.waitForTimeout(4000);
  const seen = await tab.evaluate(() => ({
    mounted: (window as any).mounted === true,
    faults: [...new Set<string>((window as any).faults ?? ["the page script never ran"])],
    english: document.getElementById("shell-a")!.innerText,
    german: document.getElementById("shell-b")!.innerText,
    map: document.getElementById("map")!.innerText,
  }));
  const spoken = /Settings|Display/u.test(seen.english) && /Einstellungen|Anzeige/u.test(seen.german), started = seen.mounted && spoken && seen.faults.length === 0;
  console.log(started ? "STARTED" : "DOES NOT START", process.argv[2] ?? "live", `| shell en ${seen.english.length} signs, de ${seen.german.length} signs | map ${seen.map.length === 0 ? "empty" : /nicht verfügbar|not available|unavailable/iu.test(seen.map) ? "shown, canvas not available" : "shown"}`);
  for (const fault of seen.faults.slice(0, 5)) console.log(fault.split("\n").slice(0, 5).join("\n").slice(0, 600));
  process.exitCode = started ? 0 : 1;
} finally {
  await browser.close();
  server.stop(true);
}
