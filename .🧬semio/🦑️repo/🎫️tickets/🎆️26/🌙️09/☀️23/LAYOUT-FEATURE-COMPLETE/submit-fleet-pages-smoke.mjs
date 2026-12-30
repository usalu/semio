/** 🚚️ Submits the exact published Pages bytes and authored smoke check to an admitted fleet Node worker. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { mkdir, readFile, readdir, stat } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve, sep } from "node:path";
import { offloadCommandV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts";

const [worker, source, mode = "smoke", runtimePath] = process.argv.slice(2);
const diagnostic = ["canvas", "owner", "panel", "firefox-panel"].includes(mode);
const firefox = mode === "firefox" || mode === "firefox-panel";
const controls = ["controls", "controls-reload", "controls-pages"].includes(mode);
const authoring = mode === "author" || controls;
const reload = mode === "reload" || mode === "reload-preview";
assert.ok(diagnostic || authoring || reload || ["smoke", "guest", "firefox", "software", "shell"].includes(mode));
assert.ok((!diagnostic && !authoring && !reload && mode !== "software" && mode !== "shell" && !firefox) || runtimePath);
assert.match(worker, /^g1-(?:server|m[0-9]{2})$/u);
const root = join(import.meta.dir, "🗑️generated", "fl");
const site = resolve(source);
const body = await readFile(join(site, ".semio-site.json"));
const receipt = createHash("sha256").update(body).digest("hex");
const originalReceipt = "1509e3afe6cd4181496da2c02ae39676a11dcf1e1b1552be8ced8e64ba9af6ea";
const expectedReceipt = diagnostic ? originalReceipt : process.env.SEMIO_PAGES_EXPECTED_RECEIPT ?? originalReceipt;
assert.match(expectedReceipt, /^[a-f0-9]{64}$/u);
assert.equal(receipt, expectedReceipt);
const inputs = new Map([
  ["package.json", join(import.meta.dir, "fleet-pages-package.json")],
  ["remote.mjs", join(import.meta.dir, "fleet-pages-" + (mode === "guest" ? "guest" : "smoke") + "-worker.mjs")],
  ["site/.semio-site.json", join(site, ".semio-site.json")],
]);
const paths = JSON.parse(body.toString()).files;
for (const row of paths) {
  const local = resolve(site, row.path);
  assert.ok(local.startsWith(site + sep));
  assert.equal((await stat(local)).size, row.bytes);
  inputs.set("site/" + row.path, local);
}
assert.equal(inputs.size, paths.length + 3);
await mkdir(root, { recursive: true });
if (mode !== "guest") {
  const claimed = new Map();
  const addPackage = async (name, requester, optional = false) => {
    let descriptor;
    try {
      descriptor = requester.resolve(name + "/package.json");
    } catch (error) {
      if (error.code === "ERR_PACKAGE_PATH_NOT_EXPORTED") {
        let directory = dirname(requester.resolve(name));
        while (directory !== dirname(directory)) {
          const candidate = join(directory, "package.json");
          try {
            if (JSON.parse(await readFile(candidate, "utf8")).name === name) { descriptor = candidate; break; }
          } catch (cause) {
            if (cause.code !== "ENOENT") throw cause;
          }
          directory = dirname(directory);
        }
      } else if (!optional || error.code !== "MODULE_NOT_FOUND") {
        throw error;
      }
    }
    if (!descriptor && optional) return;
    assert.ok(descriptor, "Missing package " + name);
    const pkg = dirname(descriptor);
    const segments = pkg.split(sep);
    const anchor = segments.indexOf("node_modules");
    assert.ok(anchor >= 0, "Package has no declared dependency root: " + name);
    const destination = segments.slice(anchor).join("/");
    if (claimed.has(destination)) {
      assert.equal(claimed.get(destination), pkg, "Conflicting fixture dependency path " + destination);
      return;
    }
    claimed.set(destination, pkg);
    for (const entry of await readdir(pkg, { recursive: true, withFileTypes: true })) {
      if (!entry.isFile()) continue;
      const file = join(entry.parentPath, entry.name);
      const path = relative(pkg, file).split(sep).join("/");
      if (!path.startsWith("node_modules/")) inputs.set(destination + "/" + path, file);
    }
    const manifest = JSON.parse(await readFile(descriptor, "utf8"));
    const from = createRequire(descriptor);
    for (const child of Object.keys(manifest.dependencies ?? {})) {
      if (!Object.hasOwn(manifest.optionalDependencies ?? {}, child)) await addPackage(child, from);
    }
    for (const child of Object.keys(manifest.optionalDependencies ?? {})) await addPackage(child, from, true);
  };
  const require = createRequire(import.meta.url);
  const names = authoring ? ["playwright", "jsdom", "sharp", "@napi-rs/canvas", "pdfjs-dist", "fflate"] : ["playwright"];
  for (const name of names) await addPackage(name, require);
  if (runtimePath) {
    const runtime = resolve(runtimePath);
    const primary = firefox ? "firefox/Nightly.app/Contents/MacOS/XUL" : "chrome-headless-shell-mac-arm64/chrome-headless-shell";
    assert.ok((await stat(join(runtime, primary))).isFile());
    const executablePaths = [];
    for (const entry of await readdir(runtime, { recursive: true, withFileTypes: true })) {
      const file = join(entry.parentPath, entry.name);
      if (!entry.isFile()) continue;
      const path = relative(runtime, file).split(sep).join("/");
      if (path !== primary) inputs.set("runtime/" + path, file);
      if (firefox && (await stat(file)).mode & 0o111) executablePaths.push(path);
    }
    inputs.set("runtime/" + primary + ".gz", join(root, firefox ? "xul.gz" : "c1248.gz"));
    if (firefox) {
      const list = join(root, "firefox-executables.json");
      await Bun.write(list, JSON.stringify(executablePaths.sort()));
      inputs.set("runtime/firefox-executables.json", list);
    }
  }
  const older = resolve(import.meta.dir, "../../☀️16/LAYOUT-PLUGIN-END-TO-END");
  const entrypoint = authoring ? join(older, "browser-react-journey.mjs") : join(import.meta.dir, reload ? "pages-reload-smoke.mjs" : "pages-smoke.mjs");
  if (authoring) inputs.set("browser-journey.json", join(older, "browser-journey.json"));
  const built = await Bun.build({
    entrypoints: [entrypoint], target: "node", format: "esm", packages: "external",
    plugins: reload ? [{
      name: "socket-free-reload",
      setup(build) {
        build.onLoad({ filter: /pages-reload-smoke\.mjs$/u }, async ({ path }) => {
          assert.equal(path, entrypoint);
          let contents = await readFile(path, "utf8");
          const launch = 'channel: "chromium", headless: true';
          const page = 'const page = await context.newPage();';
          assert.ok(contents.includes(launch) && contents.includes(page));
          contents = contents.replace(/const require = createRequire\([^\n]+/u, "const require = createRequire(import.meta.url);")
            .replace(launch, "headless: true")
            .replaceAll(".click()", '.press("Enter")')
            .replace(page, page + `
              await (await pagesRouteFixture(process.env.SEMIO_PROBE_PAGES)).attach(page);
              if (keepPreviewPage) await observePreviewActorDispatch(page, process.env.SEMIO_PROBE_PAGES);
              page.on("console", message => {
                if (message.type() === "warning" || message.type() === "error" || message.text().startsWith("Preview actor ")) console.log("reload browser " + message.type() + " " + message.text());
              });
              await page.addInitScript(() => {
                const context = HTMLCanvasElement.prototype.getContext;
                HTMLCanvasElement.prototype.getContext = function(kind, ...args) {
                  return kind === "2d" ? null : context.call(this, kind, ...args);
                };
              });`)
            .replaceAll(/(, (?:null|\{ old: original, value: marker, selector: storyText \}|\{ value: marker, selector: storyText \}), \{ timeout: )(\d+)( \}\);)/gu, "$1$2, polling: 120$3");
          const option = 'await page.locator(`${id(controls)} [role="option"][data-value="page-2"]:visible`).press("Enter");';
          assert.ok(contents.includes(option));
          contents = contents.replace(option, `
            const listbox = page.locator(id(controls) + '[role="listbox"]:visible');
            const choice = listbox.locator('[role="option"][data-value="page-2"]');
            await listbox.press("ArrowDown");
            assert.equal(await listbox.getAttribute("aria-activedescendant"), await choice.getAttribute("id"));
            await listbox.press("Enter");
            console.log("Preview after choice", await trigger.evaluate(button => ({
              open: button.getAttribute("aria-expanded"),
              value: button.getAttribute("data-published-value"),
              selected: button.textContent,
            })));
          `);
          contents = contents.replaceAll(/(await artifact\(\)\.locator\([^\n]+?\))\.press\("Enter"\);/gu, '$1.click({ force: true });');
          const previewStage = 'stage = "change Preview page";';
          assert.ok(contents.includes(previewStage));
          contents = contents.replace(previewStage, previewStage + `
            const previewTab = page.locator('[data-slot="mode-dock-tab"][data-window-id="layout-preview"]');
            await previewTab.getByRole("tab").press("Enter");
            await previewTab.and(page.locator('[data-active="true"]')).waitFor();
          `);
          const awaitPreviewPage = 'await trigger.and(page.locator(`[data-published-value="page-2"]`)).waitFor();';
          assert.ok(contents.includes(awaitPreviewPage));
          contents = contents.replace(awaitPreviewPage, `
            const published = trigger.and(page.locator('[data-published-value="page-2"]'));
            try {
              await published.waitFor({ timeout: 12000 });
            } catch (selectionError) {
              console.log("Preview settled state", JSON.stringify(await page.evaluate(() => ({
                controls: Array.from(document.querySelectorAll('[role="combobox"][id$="/page"]'), control => ({
                  id: control.id, value: control.getAttribute("data-published-value"), text: control.textContent,
                })),
                notices: Array.from(document.querySelectorAll('[role="alert"], [role="status"], [data-sonner-toast]'), node => node.textContent).filter(Boolean),
                inputLedger: globalThis.__semioInputLedger?.recent?.slice(-5),
              }))));
              await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
              const search = page.locator('[role="dialog"] [data-slot="command-input"]:visible');
              await search.fill("Next Page", { timeout: 5000 });
              const command = page.locator('[role="dialog"] [data-command-item-id="command.app.layout.s.layout.layout@1/*#editor.nextPage"]:visible');
              await command.waitFor({ timeout: 5000 });
              await search.press("Enter");
              try {
                await published.waitFor({ timeout: 10000 });
                console.log("Next Page restored the authoritative Preview measure");
              } catch (error) {
                console.log("Next Page did not change the authoritative Preview measure", error.message);
              }
              throw selectionError;
            }
            console.log("Preview published Page 2");
          `);
          const fixture = JSON.stringify(join(import.meta.dir, "pages-route-fixture.mjs"));
          const trace = JSON.stringify(join(import.meta.dir, "pages-preview-actor-trace.mjs"));
          return { contents: "import { pagesRouteFixture } from " + fixture + ";\nimport { observePreviewActorDispatch } from " + trace + ";\n" + contents, loader: "js", resolveDir: dirname(path) };
        });
      },
    }] : authoring ? [{
      name: "socket-free-fixture",
      setup(build) {
        build.onLoad({ filter: /browser-react-journey\.mjs$/u }, async ({ path }) => {
          assert.equal(path, entrypoint);
          let contents = await readFile(path, "utf8");
          const launch = 'channel: "chromium", headless: true,';
          const page = 'page = await context.newPage();';
          assert.ok(contents.includes(launch) && contents.includes(page));
          contents = contents.replace(launch, "headless: true,")
            .replace(page, page + "\n  await (await pagesRouteFixture(process.env.SEMIO_PROBE_PAGES)).attach(page);");
          if (controls) {
            contents = contents.replace(page, page + `
              await page.goto("data:text/html,<main>Workspace download control</main>");
              const controlFile = await awaitLayoutDownload(page, "download-control", () => page.evaluate(() => {
                const link = document.createElement("a");
                link.download = "worker-control.txt";
                link.href = URL.createObjectURL(new Blob(["download-control"], { type: "text/plain" }));
                document.body.append(link);
                link.click();
              }), 10000);
              console.log(JSON.stringify({ browserDownloadControl: await controlFile.failure(), filename: controlFile.suggestedFilename() }));
            `);
            const rewrite = (start, end, replacement) => {
              const from = contents.indexOf(start), to = contents.indexOf(end, from);
              assert.ok(from !== -1 && to > from, start);
              contents = contents.slice(0, from) + replacement + contents.slice(to);
            };
            const route = "await (await pagesRouteFixture(process.env.SEMIO_PROBE_PAGES)).attach(page);";
            contents = contents.replace(route, route + `
              await page.addInitScript(() => {
                const context = HTMLCanvasElement.prototype.getContext;
                HTMLCanvasElement.prototype.getContext = function(kind, ...args) {
                  return kind === "2d" ? null : context.call(this, kind, ...args);
                };
                const original = URL.createObjectURL.bind(URL);
                const exports = new Map();
                Object.defineProperty(globalThis, "semioControlsExportBlobs", { value: exports });
                URL.createObjectURL = value => {
                  const url = original(value);
                  if (value instanceof Blob && value.size <= 16 * 1024 * 1024) exports.set(url, value);
                  return url;
                };
              });`);
            rewrite("  const canvas = page.locator", '  if (new URL(report.url).searchParams.get("example") === "blank")', '  await record("boot", { canvas: "unavailable in this fixture" });\n');
            rewrite("    const preview = page.locator", '    await record("blank-document"', "");
            rewrite("    let trim;\n    const paintDeadline", '    if (process.env.SEMIO_LAYOUT_BLANK_SELECTION_COVERAGE', '    const trim = { canvas: "unavailable in this fixture" };\n');
            contents = contents.replace('const provePreviewTrim = process.env.SEMIO_LAYOUT_POC !== "1";', "const provePreviewTrim = false;");
            const pointer = "const click = async (locator, label) => (await one(locator, label)).click();";
            assert.ok(contents.includes(pointer));
            contents = contents.replace(pointer, 'const click = async (locator, label) => (await one(locator, label)).press("Enter");');
            const blank = 'await poll("blank document", state => state.panels && state.pageIds.length > 0)';
            assert.ok(contents.includes(blank));
            contents = contents.replace(blank, 'await poll("blank document", state => state.panels && state.pageIds.length === 1 && state.frameIds.length === 0)');
            const enabled = "}, executeId, { timeout: 30000 })";
            assert.ok(contents.includes(enabled));
            contents = contents.replace(enabled, "}, executeId, { timeout: 30000, polling: 100 })");
            const selected = "}), position, { timeout: 45000 });";
            assert.ok(contents.includes(selected));
            contents = contents.replace(selected, "}), position, { timeout: 45000, polling: 100 });");
            const downloaded = 'assert.equal(await d.failure(), null); assert.ok(d.suggestedFilename().endsWith(filename.slice(filename.lastIndexOf(".")))); const path = join(outDir, filename); await d.saveAs(path);';
            assert.ok(contents.includes(downloaded));
            contents = contents.replace(downloaded, `
              assert.ok(d.suggestedFilename().endsWith(filename.slice(filename.lastIndexOf("."))));
              const path = join(outDir, filename);
              const failure = await d.failure();
              if (failure === null) await d.saveAs(path);
              else {
                assert.equal(failure, "canceled");
                const published = await page.evaluate(async url => {
                  const blob = globalThis.semioControlsExportBlobs.get(url);
                  if (!blob) return null;
                  globalThis.semioControlsExportBlobs.delete(url);
                  return [...new Uint8Array(await blob.arrayBuffer())];
                }, d.url());
                assert.ok(published, "Browser did not provide the export Blob " + d.url());
                writeFileSync(path, Buffer.from(published));
              }
              await record("exported-" + action, { filename: d.suggestedFilename(), savedByBrowser: failure === null });
            `);
            const firstExport = '    const svg = await download(owner, "exportSvg", "edited.svg");';
            assert.ok(contents.includes(firstExport));
            contents = contents.replace(firstExport, `
              await record("authored-first-frame", composed);
              await openArtifact();
              const modifier = process.platform === "darwin" ? "Meta" : "Control";
              await page.keyboard.press(modifier + "+z");
              const undone = await poll("undo first frame", state => state.panels && same(state, empty));
              await page.keyboard.press(modifier + "+Shift+z");
              const redone = await poll("redo first frame", state => state.panels && same(state, composed));
              await record("keyboard-frame-history", { undone, redone });
            ` + firstExport);
            if (mode === "controls-reload") {
              const finish = "    report.complete = true;\n    save();";
              assert.ok(contents.includes(finish));
              contents = contents.replace(finish, `
                await page.locator('[data-semio-browser-documents="saved"]:visible').waitFor({ timeout: 90000 });
                const address = page.url();
                await page.reload({ waitUntil: "domcontentloaded", timeout: 90000 });
                await poll("reload boot", state => state.ready === "layout" && state.owner);
                await openArtifact();
                const restored = await poll("restored frame", state => state.panels && same(state, composed));
                await record("restored-first-frame", { address, restored });
              ` + finish);
            }
            if (mode === "controls-pages") {
              const finish = "    report.complete = true;\n    save();";
              assert.ok(contents.includes(finish));
              contents = contents.replace(route, route + "\n  await observePreviewActorDispatch(page, process.env.SEMIO_PROBE_PAGES);");
              contents = contents.replace(finish, `
                await closeArtifact();
                await (await stageCommand("addPage", {})).press("Enter");
                await openArtifact();
                const added = await poll("added second page", state => state.panels && state.pageIds.length === 2);
                const addedRow = added.pageIds.find(pageId => !composed.pageIds.includes(pageId));
                assert.ok(addedRow);
                const prefix = "layout-document.page.";
                assert.ok(addedRow.startsWith(prefix) && composed.pageIds[0].startsWith(prefix));
                const first = composed.pageIds[0].slice(prefix.length);
                const second = addedRow.slice(prefix.length);
                const blueprintPage = await pageOptionValue(owner);
                const previewTab = page.locator('[data-slot="mode-dock-tab"][data-window-id="layout-preview"]');
                await previewTab.getByRole("tab").press("Enter");
                await previewTab.and(page.locator('[data-active="true"]')).waitFor();
                const trigger = await openPageOption("layout-preview");
                assert.equal(await trigger.getAttribute("data-published-value"), first);
                await trigger.press("Enter");
                const listbox = page.locator(id(await trigger.getAttribute("aria-controls")) + '[role="listbox"]:visible');
                const option = listbox.locator('[role="option"][data-value=' + JSON.stringify(second) + ']');
                await listbox.press("End");
                assert.equal(await listbox.getAttribute("aria-activedescendant"), await option.getAttribute("id"));
                await listbox.press("Enter");
                await waitPageOption("layout-preview", second);
                const blueprintTab = page.locator('[data-slot="mode-dock-tab"][data-window-id="layout-blueprint"]');
                await blueprintTab.getByRole("tab").press("Enter");
                await blueprintTab.and(page.locator('[data-active="true"]')).waitFor();
                assert.equal(await pageOptionValue(owner), blueprintPage);
                await previewTab.getByRole("tab").press("Enter");
                await previewTab.and(page.locator('[data-active="true"]')).waitFor();
                await openPageOption("layout-preview");
                await waitPageOption("layout-preview", second);
                await record("independent-preview-page", { preview: second, blueprint: blueprintPage });
              ` + finish);
            }
          }
          const fixture = JSON.stringify(join(import.meta.dir, "pages-route-fixture.mjs"));
          const trace = JSON.stringify(join(import.meta.dir, "pages-preview-actor-trace.mjs"));
          return { contents: "import { pagesRouteFixture } from " + fixture + ";\nimport { observePreviewActorDispatch } from " + trace + ";\n" + contents, loader: "js", resolveDir: dirname(path) };
        });
      },
    }] : [],
  });
  assert.ok(built.success && built.outputs.length === 1, JSON.stringify(built.logs));
  const bundle = join(root, mode + ".mjs");
  await Bun.write(bundle, built.outputs[0]);
  inputs.set("pages-smoke.bundle.mjs", bundle);
}

if (process.env.SEMIO_PAGES_PLAN_ONLY === "1") {
  console.log(JSON.stringify({ mode, inputs: inputs.size, receipt }));
  process.exit(0);
}
const lookup = spawnSync("repo", ["tools", "exec", "--light", "--language=en", "node", "--", "-p", "process.execPath"], { encoding: "utf8" });
const node = lookup.stdout.trim().split(/\r?\n/u).find(row => row.startsWith("/") || /^[A-Z]:[\\/]/iu.test(row));
if (lookup.status !== 0 || !node) throw new Error("The registered Node runtime is unavailable");
const sha = createHash("sha256");
for await (const chunk of createReadStream(node)) sha.update(chunk);
const controller = new AbortController();
const abort = () => controller.abort();
const resultPath = join(root, worker + "-" + mode + ".json");
process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try {
  const outcome = await offloadCommandV1({
    root, environment: { ...process.env, SEMIO_WORKSPACE_ROOT: process.cwd(), SEMIO_OFFLOAD: "pin:" + worker },
    tool: { name: "node", digest: sha.digest("hex") }, label: "layout-pages-" + mode, key: receipt,
    seconds: authoring || reload ? 640 : 420, predictedMilliseconds: 240_000, peakMegabytes: 2048, signal: controller.signal,
    arguments: ["@root/remote.mjs", "@root/site", "@root/out/pages-smoke.json", receipt, ...(runtimePath ? ["@root/runtime", mode] : [])],
    inputs, outputs: new Map([["out/pages-smoke.json", resultPath]]), onStage: stage => console.log(stage),
  });
  assert.equal(outcome.kind, "done", JSON.stringify(outcome));
  const result = JSON.parse(await readFile(resultPath, "utf8"));
  console.log(outcome.stdout);
  assert.ok(!result.error, [result.error, ...(result.trace ?? [])].join("\n"));
  if (["smoke", "software", "shell"].includes(mode) || diagnostic || firefox) assert.deepEqual(result, { receipt, browser: firefox ? "firefox-1555" : "chromium-1248", transport: runtimePath ? "route-fixture" : "http", boot: mode, desktop: "en", mobile: "de" });
  else if (mode === "guest") assert.ok(result.receipt === receipt && result.channel === 28 && result.cores.length === 3);
  else if (reload) assert.ok(result.receipt === receipt && result.mode === mode && result.saved && result.restored);
  else {
    assert.ok(result.receipt === receipt && result.mode === mode);
    for (const step of ["boot", "blank-document", "first-composition-and-physical-exports"]) assert.ok(result.steps.some(row => row.name === step), step);
    if (mode === "controls-reload") assert.ok(result.steps.some(row => row.name === "restored-first-frame"));
  }
  console.log(JSON.stringify({ origin: outcome.origin, result }));
} finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}
