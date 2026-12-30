/** 🚪️ Builds a small Vite page through the same browser-entry and distribution naming contracts as Energy. */
import {strict as assert} from "node:assert";
import {mkdir, mkdtemp, rm, writeFile} from "node:fs/promises";
import {join, relative, resolve} from "node:path";
import {JSDOM} from "jsdom";
import {build} from "vite";
import {
  DISTRIBUTION_LAYOUT, distributionChunkName, distributionLayoutWithBrowserEntryV1,
} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🟦️.ts";

const workspace = resolve(import.meta.dirname, "../../../../../../../..");
const generated = join(import.meta.dirname, "../🗑️generated");
const sourcePath = (path: string) => relative(workspace, path).replaceAll("\\", "/");
await mkdir(generated, {recursive: true});
const root = await mkdtemp(join(generated, "vite-entry-"));
try {
  const html = join(root, "index.html"), entry = join(root, "entry.ts");
  await writeFile(html, "<!doctype html><html><head><title>Fixture</title></head><body></body></html>");
  await writeFile(entry, 'globalThis.document.body.dataset.fixture = String(await Promise.resolve("energy"));\n');
  const browserEntry = "/@fs/" + entry.replaceAll("\\", "/"), page = sourcePath(html);
  const layout = distributionLayoutWithBrowserEntryV1({
    ...DISTRIBUTION_LAYOUT,
    entry: {...DISTRIBUTION_LAYOUT.entry, source: page},
    chunks: DISTRIBUTION_LAYOUT.chunks.map(chunk => chunk.source === DISTRIBUTION_LAYOUT.entry.source ? {...chunk, source: page} : chunk),
  }, workspace, browserEntry);
  const output = await build({
    root, configFile: false, cacheDir: join(root, "cache"), logLevel: "silent",
    plugins: [{name: "fixture-energy-entry", transformIndexHtml: {order: "pre", handler: text => text.replace("</body>", `<script type="module" src="${browserEntry}"></script></body>`)}}],
    build: {write: false, target: "esnext", minify: false, rollupOptions: {input: html, output: {
      entryFileNames: chunk => distributionChunkName(layout, {facadeModuleId: chunk.facadeModuleId === null ? null : sourcePath(chunk.facadeModuleId), moduleIds: chunk.moduleIds.map(sourcePath)}),
    }}},
  });
  assert.ok(!Array.isArray(output) && "output" in output);
  const builtPage = output.output.find(file => file.type === "asset" && file.fileName === "index.html");
  assert.ok(builtPage && builtPage.type === "asset");
  const dom = new JSDOM(String(builtPage.source));
  try {
    const script = dom.window.document.querySelector('script[type="module"]')?.getAttribute("src");
    const bundle = output.output.find(file => file.type === "chunk" && script === "/" + file.fileName);
    assert.ok(bundle && bundle.type === "chunk");
    assert.match(bundle.fileName, /^🧶️bundles\/🚀️bootstrap-[\w-]+\.js$/u);
    assert.equal(bundle.facadeModuleId, html);
    assert.ok(bundle.moduleIds.includes(entry));
    console.log(JSON.stringify({entry: bundle.fileName, ownsSource: true, files: output.output.length}));
  } finally {dom.window.close();}
} finally {
  await rm(root, {recursive: true, force: true});
}
