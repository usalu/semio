import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";

const reader = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛬️natural-file-drop/🟦️.ts");
const fixture = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛬️natural-file-drop/🧫️fixtures/folder-scan.json").json();
const bundle = await Bun.build({
  entrypoints: ["folder-test"], target: "browser",
  plugins: [{ name: "folder-test", setup(builder) {
    builder.onResolve({ filter: /^folder-test$/ }, ({ path }) => ({ path, namespace: "entry" }));
    builder.onLoad({ filter: /.*/, namespace: "entry" }, () => ({
      resolveDir: process.cwd(),
      contents: "export { readDroppedTreeV1 } from " + JSON.stringify(reader) + ";",
    }));
  } }],
});
assert.ok(bundle.success, bundle.logs.join("\n"));
const code = await bundle.outputs[0]!.text();
const browser = await chromium.launch({ headless: true, channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
try {
  const page = await browser.newPage();
  await page.route("https://folder-scan.test/**", route => route.fulfill({
    contentType: route.request().url().endsWith("app.js") ? "text/javascript" : "text/html",
    body: route.request().url().endsWith("app.js") ? code : "<title>Folder scan test</title>",
  }));
  await page.goto("https://folder-scan.test/");
  const result = await page.evaluate(async data => {
    const { readDroppedTreeV1 } = await import("/app.js");
    const file = (name, folder = "") => {
      const content = folder + name;
      return { name, isFile: true, isDirectory: false, file: done => done(new File([content], name)) };
    };
    const folder = (name, children) => ({
      name, isFile: false, isDirectory: true,
      createReader() {
        let started = false;
        return { readEntries(done) {
          queueMicrotask(() => { done(started ? [] : children); started = true; });
        } };
      },
    });
    let pending;
    const slow = { name: data.folder, isFile: false, isDirectory: true, createReader: () => ({ readEntries: done => { pending = done; } }) };
    const controller = new AbortController();
    const scanned = [];
    const cancelled = readDroppedTreeV1([slow], { signal: controller.signal, progress: count => scanned.push(count) }).catch(error => error.name);
    controller.abort();
    const status = await cancelled;
    pending([file(data.later)]);
    const [model, mesh, image] = data.files;
    const contents = [file(model), folder("models", [file(mesh.split("/").at(-1), "models/"), file(image.split("/").at(-1), "models/")])];
    const progress = [];
    const files = await readDroppedTreeV1([folder(data.folder, contents)], { progress: count => progress.push(count) });
    return { status, scanned, progress, files: await Promise.all(files.map(async file => [file.name, await file.text()])) };
  }, fixture);
  assert.equal(result.status, "AbortError");
  assert.deepEqual(result.scanned, []);
  assert.deepEqual(result.progress, fixture.progress);
  assert.deepEqual(result.files, [...fixture.files].sort().map(path => [fixture.folder + "/" + path, path]));
  console.log(JSON.stringify(result));
} finally { await browser.close(); }
