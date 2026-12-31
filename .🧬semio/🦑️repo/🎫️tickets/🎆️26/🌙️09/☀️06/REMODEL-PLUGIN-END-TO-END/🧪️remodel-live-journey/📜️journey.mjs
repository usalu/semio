/** 🧭️ Live journey of the served remodel playground in a headless browser: real file inputs, panel clicks, console watch.
 * A server that does not answer on the default address is started for the run and stopped after it (--keep-server keeps it).
 * Usage: bun <this file> [--steps a,b] [--url http://127.0.0.1:60345/] [--out <dir>] [--list] [--packed | --authored-site-audit <file>] [--panels tasks,tool-runs] [--soak-seconds 300] [--source example|import] [--max-repeats 1] [--browser chromium|firefox|webkit]
 * Writes <out>/report.json and one screenshot per step; exit 0 only when every selected step passed. Needs no Cargo. */
import { saveCurrentBrowserDocumentV1, openBrowserDocumentFileV1, waitForBrowserDocumentSavedV1 } from "./📜️document-library-journey.mjs";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { verifyAuthoredCoreRouteInPageV1 } from "./📜️authored-core-route.mjs";
import { checkAuthoredSitePinsV1, readAuthoredSiteAuditV1 } from "./📜️authored-site-pins.mjs";
import { runLocalRecoveryV1 } from "./📜️local-recovery.mjs";
import { fatalConsoleSince } from "./📜️console-window.mjs";
import { secondaryFailureEvidence } from "./📜️secondary-evidence.mjs";
import { createRequire } from "node:module";
import { createReadStream, mkdirSync, readFileSync, writeFileSync, existsSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { exportPanelGlbV1, shellSteps } from "./📜️shell-steps.mjs";
import { reconstructionMeshWitnessV1, sameReconstructionWitnessV1 } from "./📜️reconstruction-witness.mjs";
import { toolSteps } from "./📜️tools-steps.mjs";
import { pointQualityCounts } from "./📜️point-quality.mjs";
import { createPackedCoreLoaderV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📥️loader/🟦️.ts";
import { PACKED_SITE_POLICY_V1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";
import { repoPlaywrightBrowsersPath } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const ticket = resolve(here, "..");
const repo = resolve(ticket, "../../../../../../..");
const copy = process.env.SEMIO_PLAYGROUND_COPY;
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(repo);
const { chromium, firefox, webkit } = createRequire(copy ? resolve(copy, "package.json") : import.meta.url)("@playwright/test");
const option = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at < 0 ? fallback : process.argv[at + 1];
};
const base = option("url", "http://127.0.0.1:60345/");
const out = resolve(option("out", join(ticket, "🗑️generated/live-journey")));
const assets = join(repo, "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🛰️synthetic-orbit/🖼️assets");
export const orbitFrames = Array.from({ length: 36 }, (_, index) => join(assets, `🎞️frame-${String(index).padStart(2, "0")}.png`));
const trapWords = ["Plugin Recovery", "Plugin-Wiederherstellung", "native turn capacity", "RuntimeError", "unreachable"];

class Failure extends Error {}
const must = (condition, reason) => {
  if (!condition) throw new Failure(reason);
};

/** 🖥️ One browser page with its console record; `text` is the collapsed visible text, `idle` waits until it settles. */
export async function openSession(browser, { example = "demo", query = "", locale = "en-US", component } = {}) {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale, acceptDownloads: true });
  if (component)
    await context.route(url => decodeURIComponent(url.pathname).includes("plugin-modules/📸️remodel/"), async route => {
      const file = join(component, decodeURIComponent(new URL(route.request().url()).pathname).split("📸️remodel/").slice(1).join("📸️remodel/"));
      const response = await route.fetch();
      if (!existsSync(file)) return route.fulfill({ response });
      const headers = { ...response.headers() };
      delete headers["content-length"];
      delete headers["content-encoding"];
      return route.fulfill({ response, headers, body: readFileSync(file) });
    });
  const traceRuntime = process.env.SEMIO_REMODEL_TRACE_RUNTIME === "1";
  if (traceRuntime) await context.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  const page = await context.newPage();
  const console_ = [], started = Date.now();
  const record = (kind, value) => console_.push({ at: (Date.now() - started) / 1000, kind, text: String(value).slice(0, 1500) });
  page.on("console", message => {
    const messageText = message.text();
    if (traceRuntime && /command silent turns|typed-operation silent units|more-work streak/.test(messageText)) {
      if (console_.filter(row => row.kind === "trace").length >= 160)
        console_.splice(console_.findIndex(row => row.kind === "trace"), 1);
      record("trace", messageText);
    } else if (["error", "warning"].includes(message.type()) || trapWords.some(word => messageText.includes(word))) record(message.type(), messageText);
  });
  page.on("pageerror", error => record("pageerror", [String(error), error.stack].filter(Boolean).join("\n")));
  page.on("crash", () => record("error", "page crashed"));
  page.on("response", response => {
    if (response.status() >= 400) record("error", `${response.status()} ${decodeURIComponent(response.url())}`);
  });
  const session = {
    page,
    console: console_,
    marks: {},
    now: () => (Date.now() - started) / 1000,
    text: () => page.evaluate(() => document.body.innerText.replace(/\s+/g, " ")),
    panel: id => page.locator(`[id="${id}"]`),
    async healthy() {
      const text = await session.text();
      const counted = /(\d+) (?:photos?|Fotos?)\b/.exec(text);
      if (counted) session.marks.photos = Number(counted[1]);
      for (const word of trapWords) must(!text.includes(word), `page shows "${word}": …${text.slice(Math.max(0, text.indexOf(word) - 80), text.indexOf(word) + 300)}…`);
      const bad = fatalConsoleSince(console_, session.consoleStart ?? 0, trapWords);
      must(bad.length === 0, `console: ${bad[0]?.text.slice(0, 400)}`);
      return text;
    },
    async idle({ quiet = 5, timeout = 600, until } = {}) {
      const deadline = Date.now() + timeout * 1000;
      let previous = "", calm = 0;
      while (Date.now() < deadline) {
        await page.waitForTimeout(1000);
        const text = await session.healthy();
        const busy = await page.locator("progress").count();
        calm = busy === 0 && text === previous && (!until || until(text)) ? calm + 1 : 0;
        previous = text;
        if (calm >= quiet) return text;
      }
      throw new Failure(`not idle within ${timeout} s: ${previous.slice(0, 500)}`);
    },
    async awaitPhotos(count, timeout = 240) {
      const started = Date.now();
      for (let text = ""; Date.now() - started < timeout * 1000; await page.waitForTimeout(1000)) {
        text = await session.healthy();
        if (session.marks.photos >= count) return text;
      }
      throw new Failure(`import stalled at ${session.marks.photos ?? 0} of ${count} photos after ${timeout} s`);
    },
    async show(id) {
      const tab = session.panel(id).first();
      must(await tab.isVisible(), `panel tab ${id} is not visible`);
      if ((await tab.getAttribute("aria-selected")) !== "true" && (await tab.getAttribute("aria-pressed")) !== "true") await tab.click();
      await page.waitForTimeout(800);
    },
    async importFiles(label, files) {
      session.marks = { panel: session.marks.panel, importStarted: session.now() };
      const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
      await page.getByText(label, { exact: true }).first().click();
      await (await chooser).setFiles(files);
    },
    close: () => context.close(),
  };
  await page.goto(`${base}?example=${example}${query}`, { timeout: 120000 });
  await page.locator('[data-slot="mode-dock-tab"]').first().waitFor({ timeout: 120000 });
  await page.locator('[id="remodeling.media"]').first().waitFor({ timeout: 120000 });
  await page.waitForTimeout(2000);
  return session;
}

/** 🔁️ Opens and closes every panel tab the shell offers. */
async function togglePanels(session) {
  const visited = [];
  const ids = await session.page.locator('[data-slot="panel-tab-button"]').evaluateAll(tabs => tabs.map(tab => tab.id).filter(Boolean));
  for (const id of ids) {
    const tab = session.panel(id).first();
    if (!(await tab.isVisible().catch(() => false))) continue;
    await tab.click();
    session.marks.panel = id;
    await session.page.waitForTimeout(1200);
    await session.healthy();
    if (await tab.isVisible().catch(() => false)) await tab.click();
    await session.page.waitForTimeout(400);
    visited.push(id);
  }
  return visited;
}

const command = verb => `[id="command.app.remodel.s.remodel.remodeling@1/*#editor.${verb}"]`;
const soakSeconds = Number(option("soak-seconds", "300"));
const source = option("source", "example");
const panelNames = { tasks: "os.task-manager", "tool-runs": "framework.panel.toolRun", history: "framework.panel.history", results: "remodeling.results", media: "remodeling.media" };
const watched = option("panels", "").split(",").filter(Boolean).map(name => panelNames[name] ?? name);

/** 🗂️ Folds every open panel, which would otherwise cover the menu bar. */
async function foldPanels(session) {
  const open = '[data-slot="panel-tab-button"][aria-selected="true"], [data-slot="panel-tab-button"][aria-pressed="true"]';
  for (let turn = 0; turn < 8 && (await session.page.locator(open).count()); turn++) {
    await session.page.locator(open).last().click({ timeout: 10000 }).catch(() => {});
    await session.page.waitForTimeout(400);
  }
}

/** 🔏️ Aborts unless the component core served over HTTP is byte for byte the one the last build published. */
async function servedCore() {
  const root = option("published", "/Volumes/SemioBuild/state/b/p/m/browser/release/modules");
  const expected = process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256;
  must(expected === undefined || /^[0-9a-f]{64}$/u.test(expected), "SEMIO_REMODEL_EXPECTED_CORE_SHA256 requires a SHA-256 digest");
  const folder = readdirSync(root).find(name => name.endsWith("remodel"));
  must(folder, `no published remodel module under ${root}`);
  const name = "semio_hub_remodel_component.core.wasm";
  const fingerprint = async (stream) => {
    const hash = createHash("sha256");
    let bytes = 0;
    for await (const chunk of stream) { bytes += chunk.length; hash.update(chunk); }
    return { sha256: hash.digest("hex"), bytes };
  };
  const url = new URL(`/${encodeURIComponent("🔌️plugin-modules")}/${encodeURIComponent(folder)}/${name}`, base);
  const packed = process.argv.includes("--packed");
  const diagnostic = process.env.SEMIO_REMODEL_DIAGNOSTIC === "unoptimized-transpile-stage";
  let provenance;
  if (diagnostic) {
    must(!packed && expected !== undefined && ["127.0.0.1", "localhost", "[::1]"].includes(new URL(base).hostname), "unoptimized diagnostic requires a loopback URL, an expected core SHA and no --packed flag");
    const response = await fetch(new URL("/__semio_diagnostic__/provenance.json", base));
    must(response.ok && response.headers.get("x-semio-diagnostic") === "unoptimized-transpile-stage", "unoptimized diagnostic provenance is unavailable");
    const value = await response.json();
    must(value.diagnostic === "packed-shell-unoptimized-override" && value.optimized === false && value.noOptimizedReceipt === true && value.coreSha256 === expected, "unoptimized diagnostic provenance disagrees with the expected core");
    provenance = { diagnostic: value.diagnostic, optimized: false, coreSha256: value.coreSha256, componentSha256: value.componentSha256, sourceTreeDigest: value.sourceTreeDigest, stageKey: value.stageKey, candidateInventorySha256: value.candidateInventorySha256 };
  }
  const resource = packed ? `${url}.gz.bin` : url;
  const verify = async () => {
    if (packed) {
      const split = await createPackedCoreLoaderV1(PACKED_SITE_POLICY_V1).load(resource, response => fingerprint(response.body));
      if (split) return split;
    }
    const response = await fetch(resource);
    must(response.ok && response.body, `served core ${resource} answers ${response.status}`);
    return fingerprint(packed ? response.body.pipeThrough(new DecompressionStream("gzip")) : response.body);
  };
  const [served, built] = await Promise.all([verify(), fingerprint(createReadStream(join(root, folder, name)))]);
  must(expected === undefined || built.sha256 === expected,
    `the native materialization has core ${built.sha256}, expected the verified ${expected}`);
  must(served.bytes === built.bytes && served.sha256 === built.sha256,
    `the server serves core ${served.sha256.slice(0, 16)}, the last build published ${built.sha256.slice(0, 16)}: restart it (sh 🐍️playground-serve.sh release)`);
  return provenance ? { ...served, provenance } : served;
}

/** 🛰️ Exercises the page's installed local routing, including its Wasm gzip response. */
async function observeAuthoredCore(browser, audit) {
  const { core } = audit;
  const url = new URL("/" + core.path.split("/").map(encodeURIComponent).join("/"), base);
  const context = await browser.newContext();
  try {
    const page = await context.newPage();
    await page.goto(base, { waitUntil: "domcontentloaded", timeout: 30_000 });
    await page.waitForFunction(() => typeof globalThis.__semioRoutes === "function", null, { timeout: 30_000 });
    return await page.evaluate(verifyAuthoredCoreRouteInPageV1, {
      url: url.href,
      split: core.format === "split-gzip",
      gzip: true,
      sha256: core.sha256,
      bytes: core.bytes,
    });
  } finally {
    await context.close();
  }
}

/** 🔌️ Starts the playground server when the default address does not answer; answers the function that stops it again. */
export async function ensureServer() {
  const answers = await fetch(base).then(response => response.ok, () => false);
  if (answers || option("url")) return () => {};
  const script = name => must(spawnSync("sh", [join(ticket, name)], { cwd: repo, stdio: "inherit" }).status === 0, `${name} failed`);
  script("🐍️playground-restart.sh");
  return process.argv.includes("--keep-server") ? () => {} : () => script("🐍️playground-stop.sh");
}

/** 📂️ Runs one command from its menu bar entry. */
async function menu(session, name, verb) {
  await foldPanels(session);
  await session.panel(`ui.menuBar.${name}`).click();
  await session.page.locator(command(verb)).first().click({ timeout: 15000 });
}

/** 📥️ Runs a menu command that downloads a file and answers its bytes. */
async function download(session, verb, file) {
  const [got] = await Promise.all([
    session.page.waitForEvent("download", { timeout: 180000 }),
    menu(session, "file", verb),
  ]);
  const path = join(out, file ?? got.suggestedFilename());
  await got.saveAs(path);
  return { path, name: got.suggestedFilename(), bytes: readFileSync(path) };
}

/** 📊️ The Results panel lines. */
async function results(session) {
  await session.show("remodeling.results");
  const text = await session.idle({ quiet: 3, timeout: 120 });
  const at = text.search(/RESULTS|ERGEBNISSE/);
  must(at >= 0, `no Results section: ${text.slice(0, 400)}`);
  return text.slice(at, text.indexOf("Projection", at) > at ? text.indexOf(" Projection", at) : at + 500);
}

/** 🏃️ Records reconstruction stages and verifies that the finished run publishes a mesh. */
async function reconstruct(session, { timeout = 1500, finalize = true, watch = watched } = {}) {
  const { page } = session;
  await session.show("remodeling.run");
  const start = page.locator('[id$="framework.toolRun.ready.toolRunStart"]').first();
  const detour = !(await start.waitFor({ timeout: 8000 }).then(() => true, () => false));
  if (detour) {
    console.log("DEFECT: the Run panel offers no Start; the reconstruction tool is picked in the Tool bar first");
    await page.locator('[id="framework.category.tool"]').first().click({ timeout: 15000 });
    const tool = page.locator('[id="tool.reconstruction"]').first();
    await tool.waitFor({ timeout: 15000 });
    await page.waitForTimeout(800);
    if ((await tool.getAttribute("aria-selected")) !== "true") await tool.click({ timeout: 15000 });
    await page.waitForTimeout(800);
    await session.show("remodeling.run");
  }
  if (finalize) await watchRefusals(page);
  await start.click({ timeout: 60000 });
  for (const panel of watch) await session.panel(panel).click({ timeout: 15000 });
  const started = Date.now(), stages = [];
  let status = "", calm = 0, seen = false;
  while (Date.now() - started < timeout * 1000) {
    await page.waitForTimeout(1000);
    const text = await session.healthy();
    const running = /(?:Running|Paused|Läuft|Pausiert) · (.+?) \((\d+)\/(\d+)\)/.exec(text);
    if (running) {
      seen = true;
      calm = 0;
      if (stages.at(-1)?.stage !== running[1]) {
        const stage = { stage: running[1], index: Number(running[2]), at: (Date.now() - started) / 1000 };
        stages.push(stage);
        console.log(`Reconstruction: ${stage.stage} at ${stage.at.toFixed(1)} s`);
      }
      status = running[0];
      continue;
    }
    if (++calm >= (seen ? 5 : 30)) break;
  }
  const computeSeconds = (Date.now() - started) / 1000;
  const text = await session.text();
  must(computeSeconds < timeout, `still ${status} after ${timeout} s`);
  const out_ = { startMissingInRunPanel: detour, computeSeconds, stages, statusAfter: text.slice(text.indexOf("Results"), text.indexOf("Results") + 500) };
  if (!finalize) return out_;
  const button = page.locator('[id^="panel:remodeling.run/"][id$=".toolRunFinalize"]').first();
  if (!(await button.isVisible())) {
    must(/\bFinalized\b/u.test(text), `no published result or Finalize after the run: ${out_.statusAfter}`);
    await session.show("remodeling.results");
    const reconstructed = /Reconstructed, [1-9]\d* vertices, [1-9]\d* triangles/u;
    const mesh = page.locator('[id$="remodeling-results.mesh"]').filter({ visible: true, hasText: reconstructed }).first();
    await mesh.waitFor({ timeout: 30000 });
    const publishedMesh = await mesh.innerText();
    return { ...out_, finalization: "automatic", publishedMesh, finalizeNotices: await page.evaluate(() => window.__refusals ?? []) };
  }
  must(await button.isEnabled(), `Finalize is disabled after the run: ${out_.statusAfter}`);
  await watchRefusals(page);
  const finalizing = Date.now();
  await button.click();
  await session.idle({ quiet: 5, timeout: 600 });
  out_.finalizeSeconds = (Date.now() - finalizing) / 1000;
  out_.finalizeNotices = await page.evaluate(() => window.__refusals ?? []);
  return out_;
}

/** 🧊️ The Model window's largest canvas as a picture. */
async function modelPicture(session) {
  const boxes = await session.page.locator("canvas").evaluateAll(all => all.map((canvas, index) => ({ index, area: canvas.clientWidth * canvas.clientHeight })));
  must(boxes.length > 0, "the Model window has no canvas");
  const largest = boxes.sort((a, b) => b.area - a.area)[0];
  return session.page.locator("canvas").nth(largest.index).screenshot();
}

/** 🎨️ The share of pixels two pictures of one size differ in. */
async function changedShare(session, before, after) {
  return session.page.evaluate(
    async ([left, right]) => {
      const pixels = async data => {
        const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
        const canvas = new OffscreenCanvas(200, 200);
        const context = canvas.getContext("2d");
        context.drawImage(image, 0, 0, 200, 200);
        return context.getImageData(0, 0, 200, 200).data;
      };
      const [a, b] = [await pixels(left), await pixels(right)];
      let changed = 0;
      for (let at = 0; at < a.length; at += 4) if (Math.abs(a[at] - b[at]) + Math.abs(a[at + 1] - b[at + 1]) + Math.abs(a[at + 2] - b[at + 2]) > 45) changed++;
      return changed / (a.length / 4);
    },
    [before.toString("base64"), after.toString("base64")],
  );
}

/** 🧊️ Checks a GLB holds positions, indices and an embedded texture image. */
function readGlb(bytes, requireTexture = true) {
  must(bytes.length > 20 && bytes.readUInt32LE(0) === 0x46546c67, "not a GLB");
  must(bytes.readUInt32LE(8) === bytes.length, `GLB length ${bytes.readUInt32LE(8)} is not the file length ${bytes.length}`);
  const jsonLength = bytes.readUInt32LE(12);
  const json = JSON.parse(bytes.subarray(20, 20 + jsonLength).toString("utf8"));
  const binary = bytes.subarray(20 + jsonLength + 8);
  const primitives = (json.meshes ?? []).flatMap(mesh => mesh.primitives);
  const positions = primitives.reduce((sum, primitive) => sum + (json.accessors[primitive.attributes.POSITION]?.count ?? 0), 0);
  const indices = primitives.reduce((sum, primitive) => sum + (json.accessors[primitive.indices]?.count ?? 0), 0);
  const images = (json.images ?? []).map(image => {
    const view = json.bufferViews[image.bufferView];
    const start = view.byteOffset ?? 0;
    return { mimeType: image.mimeType, bytes: view.byteLength, signature: binary.subarray(start, start + 4).toString("hex") };
  });
  must(positions > 0, "GLB has no positions");
  must(indices >= 3 && indices % 3 === 0, `GLB has ${indices} indices`);
  if (requireTexture) must(images.some(image => image.signature === "89504e47" || image.signature.startsWith("ffd8")), "GLB has no texture image");
  return { vertices: positions, triangles: indices / 3, images, bytes: bytes.length };
}

/** 🧰 Parses the reconstructed GLB and releases a stalled test interaction before the next step. */
async function exportReconstructionMesh(session, filename, verifyWitness = false) {
  const started = await session.page.evaluate(() => performance.now());
  const preexistingStall = await session.page.locator("[data-semio-command-stall]").first().textContent({ timeout: 500 }).catch(() => null);
  const timings = () => session.page.evaluate(since => (
    ["semio.media.export.poll", "semio.media.export.actor"].map(name => ({
      name, entries: performance.getEntriesByName(name).filter(entry => entry.startTime >= since).slice(-4).map(entry => ({ ...entry.toJSON(), detail: entry.detail })),
    }))
  ), started);
  const file = await exportPanelGlbV1(session, out, filename).catch(async error => {
    const observed = JSON.stringify({ preexistingStall, timings: await timings().catch(() => []) });
    const cancel = session.page.locator("[data-semio-command-stall-cancel]").first();
    if (!(await cancel.isVisible())) throw new Failure(`${error.message}\n${observed}`);
    const status = await session.page.locator("[data-semio-command-stall]").innerText();
    await cancel.click({ timeout: 5000 });
    await cancel.waitFor({ state: "detached", timeout: 15000 });
    throw new Failure(`${error.message}\nCancelled the pending interaction: ${status}\n${observed}`);
  });
  return { file: file.path, ...readGlb(file.bytes), witness: verifyWitness ? await reconstructionMeshWitnessV1(file.bytes) : undefined, timings: await timings() };
}

/** 🖼️ Draws files in the page: the orbit frames resampled to a size, or unrelated pictures. */
async function paint(session, jobs) {
  const sources = orbitFrames.map(path => readFileSync(path).toString("base64"));
  const made = [];
  for (const job of jobs) {
    const data = await session.page.evaluate(
      async ({ job, source }) => {
        const canvas = new OffscreenCanvas(job.width, job.height);
        const context = canvas.getContext("2d");
        if (job.noise) {
          const picture = context.createImageData(job.width, job.height);
          const words = new Uint32Array(picture.data.buffer);
          for (let at = 0; at < words.length; at++) words[at] = (Math.random() * 0x1000000) | 0xff000000;
          context.putImageData(picture, 0, 0);
        } else if (source) context.drawImage(await createImageBitmap(await (await fetch(`data:image/png;base64,${source}`)).blob()), 0, 0, job.width, job.height);
        else {
          let seed = job.seed;
          const next = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
          context.fillStyle = `hsl(${next() * 360} 50% 50%)`;
          context.fillRect(0, 0, job.width, job.height);
          for (let shape = 0; shape < 120; shape++) {
            context.fillStyle = `hsl(${next() * 360} 70% ${20 + next() * 60}%)`;
            context.fillRect(next() * job.width, next() * job.height, 8 + next() * 90, 8 + next() * 90);
          }
        }
        const bytes = new Uint8Array(await (await canvas.convertToBlob({ type: job.type, quality: 0.92 })).arrayBuffer());
        let text = "";
        for (let at = 0; at < bytes.length; at += 32768) text += String.fromCharCode(...bytes.subarray(at, at + 32768));
        return btoa(text);
      },
      { job, source: job.frame === undefined ? null : sources[job.frame] },
    );
    const path = join(out, job.name);
    writeFileSync(path, Buffer.from(data, "base64"));
    made.push(path);
  }
  return made;
}

/** 🎥️ Records the orbit as a video in the page, the first second still. */
export async function recordVideo(session) {
  const sources = orbitFrames.map(path => readFileSync(path).toString("base64"));
  const recorded = await session.page.evaluate(async sources => {
    const images = await Promise.all(sources.map(async data => createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob())));
    const canvas = document.createElement("canvas");
    canvas.width = images[0].width;
    canvas.height = images[0].height;
    const context = canvas.getContext("2d");
    context.drawImage(images[0], 0, 0);
    const type = ["video/mp4;codecs=avc1.42E01E", "video/mp4", "video/webm"].find(type => MediaRecorder.isTypeSupported(type));
    const recorder = new MediaRecorder(canvas.captureStream(30), { mimeType: type, videoBitsPerSecond: 8_000_000 });
    const chunks = [];
    recorder.ondataavailable = event => chunks.push(event.data);
    const stopped = new Promise(done => (recorder.onstop = done));
    const hold = async (image, milliseconds) => {
      const until = performance.now() + milliseconds;
      while (performance.now() < until) {
        context.drawImage(image, 0, 0);
        await new Promise(requestAnimationFrame);
      }
    };
    recorder.start();
    await hold(images[0], 1000);
    for (const image of images) await hold(image, 200);
    recorder.stop();
    await stopped;
    const bytes = new Uint8Array(await new Blob(chunks).arrayBuffer());
    let text = "";
    for (let at = 0; at < bytes.length; at += 32768) text += String.fromCharCode(...bytes.subarray(at, at + 32768));
    return { type, data: btoa(text) };
  }, sources);
  const path = join(out, recorded.type.startsWith("video/mp4") ? "orbit.mp4" : "orbit.webm");
  writeFileSync(path, Buffer.from(recorded.data, "base64"));
  return path;
}

/** 📸️ Imports files into a fresh demo and answers the Media panel after quiet. */
async function importInto(state, label, files) {
  await state.session?.close();
  const session = (state.session = await openSession(state.browser));
  await session.show("remodeling.media");
  const started = Date.now();
  await session.importFiles(label, files);
  await session.idle({ timeout: 900, until: text => !/No (media streams|photos or video) imported yet/.test(text) });
  const media = await session.text();
  return { seconds: (Date.now() - started) / 1000, media: media.slice(media.indexOf("STREAMS"), media.indexOf("STREAMS") + 300) };
}

/** 🚨️ Records every alert notice the shell raises from now on, since a notice dismisses itself. */
async function watchRefusals(page) {
  await page.evaluate(() => {
    const seen = (window.__refusals = []);
    const collect = () => document.querySelectorAll('[data-semio-transient-notice][role="alert"]').forEach(notice => {
      const row = `${notice.getAttribute("data-notice-code") ?? ""} ${notice.textContent}`.trim();
      if (!seen.includes(row)) seen.push(row);
    });
    new MutationObserver(collect).observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true });
    collect();
  });
}

/** 🛑️ Fails on any refusal recorded since `watchRefusals`. */
async function mustNotRefuse(page) {
  const refusals = await page.evaluate(() => window.__refusals ?? []);
  must(refusals.length === 0, `the shell refused: ${refusals.join(" | ").slice(0, 600)}`);
}

export const panelTabs = ["framework.panel.artifact", "remodeling.run", "remodeling.media", "remodeling.results", "remodeling.parameters", "remodeling.calibration", "remodeling.tracks", "framework.panel.toolRun", "framework.chat", "framework.category.display", "framework.settings", "framework.panel.history", "os.task-manager", "framework.category.tool", "framework.category.command"];

/** 🪜️ The steps in order; `needs` names the step whose page a step continues. */
export const steps = [
  {
    id: "boot",
    title: "the page mounts within 60 s (second try after a cold server) without a SyntaxError",
    async run(state) {
      const context = await state.browser.newContext();
      const page = await context.newPage();
      const broken = [];
      const record = text => /SyntaxError|does not provide an export named/.test(text) && broken.push(String(text).slice(0, 600));
      page.on("console", message => message.type() === "error" && record(message.text()));
      page.on("pageerror", error => record([String(error), error.stack].filter(Boolean).join("\n")));
      const started = Date.now();
      let mounted = false;
      for (let attempt = 0; attempt < 2 && !mounted && !broken.length; attempt++) {
        await page.goto(`${base}?example=demo`, { timeout: 60000 }).catch(() => {});
        for (let second = 0; second < 60 && !mounted && !broken.length; second++) mounted = await page.locator('[data-slot="mode-dock-tab"]').first().waitFor({ timeout: 1000 }).then(() => true, () => false);
      }
      await context.close();
      must(!broken.length, `boot: ${broken[0]}`);
      must(mounted, "boot: the page did not mount within twice 60 s");
      return { seconds: (Date.now() - started) / 1000 };
    },
  },
  {
    id: "import",
    title: "36 orbit frames through the file input, then every panel opened and closed once, 30 s quiet",
    async run(state) {
      must(orbitFrames.every(existsSync), "orbit frames are missing");
      const session = (state.session = await openSession(state.browser));
      await session.show("remodeling.media");
      const started = Date.now();
      await session.importFiles("Import photos", orbitFrames);
      const text = await session.awaitPhotos(36);
      session.marks.idle = session.now();
      const importSeconds = (Date.now() - started) / 1000;
      const panels = await togglePanels(session);
      await session.page.waitForTimeout(30000);
      await session.healthy();
      await session.show("remodeling.media");
      const media = await session.text();
      must(/\b36\b/.test(media), `the Media panel does not count 36 frames: ${media.slice(0, 500)}`);
      return { importSeconds, panels, media: media.slice(0, 400), idleText: text.slice(0, 300) };
    },
  },
  {
    id: "import-quiet",
    repeats: 4,
    title: "36 orbit frames through the file input, then 45 s without touching or reading the page: all 36 are in",
    async run(state) {
      await state.session?.close();
      const session = (state.session = await openSession(state.browser));
      await session.show("remodeling.media");
      session.marks.panel = "remodeling.media";
      await session.importFiles("Import photos", orbitFrames);
      await session.page.waitForTimeout(45000);
      await session.healthy();
      must(session.marks.photos === 36, `untouched for 45 s the import holds ${session.marks.photos ?? 0} of 36 photos`);
      return {};
    },
  },
  {
    id: "import-photo-mime",
    title: "JPEG and PNG with swapped extensions import through the photo picker",
    async run(state) {
      await state.session?.close();
      const session = (state.session = await openSession(state.browser));
      const files = await paint(session, [
        { width: 320, height: 240, type: "image/jpeg", frame: 0, name: "jpeg-labelled-png.png" },
        { width: 320, height: 240, type: "image/png", frame: 1, name: "png-labelled-jpeg.jpg" },
      ]);
      must(readFileSync(files[0]).subarray(0, 2).toString("hex") === "ffd8", "the JPEG fixture has the wrong signature");
      must(readFileSync(files[1]).subarray(0, 4).toString("hex") === "89504e47", "the PNG fixture has the wrong signature");
      await session.show("remodeling.media");
      await session.importFiles("Import photos", files);
      await session.awaitPhotos(2, 30);
      await session.healthy();
      return { photos: 2 };
    },
  },
  {
    id: "import-large",
    title: "one photo over 30 MB and five small ones, 45 s without touching or reading the page: all six are in",
    async run(state) {
      await state.session?.close();
      const session = (state.session = await openSession(state.browser));
      const large = await paint(session, [{ width: 3700, height: 3000, type: "image/png", noise: true, name: "large-00.png" }]);
      const bytes = readFileSync(large[0]).length;
      must(bytes > 30 * 2 ** 20 && bytes <= 40 * 2 ** 20, `the large photo holds ${bytes} bytes`);
      await session.show("remodeling.media");
      await session.importFiles("Import photos", [...large, ...orbitFrames.slice(1, 6)]);
      await session.page.waitForTimeout(45000);
      await session.healthy();
      must(session.marks.photos === 6, `untouched for 45 s the import holds ${session.marks.photos ?? 0} of 6 photos`);
      return { bytes };
    },
  },
  {
    id: "import-toggle",
    repeats: 5,
    title: "36 frames, then every panel opened and closed at 100 ms, three rounds, 30 s quiet",
    async run(state) {
      await state.session?.close();
      const session = (state.session = await openSession(state.browser));
      await session.show("remodeling.media");
      await session.importFiles("Import photos", orbitFrames);
      await session.awaitPhotos(36);
      session.marks.idle = session.now();
      for (let round = 1; round <= 3; round++)
        for (const id of panelTabs)
          for (const verb of ["opened", "closed"]) {
            await session.panel(id).click({ timeout: 15000 });
            if (verb === "opened") session.marks.panel = id;
            await session.page.waitForTimeout(100);
            await session.healthy().catch(error => {
              throw new Failure(`round ${round}, ${verb} ${id}: ${error.message}`);
            });
          }
      await session.page.waitForTimeout(30000);
      await session.healthy();
      return {};
    },
  },
  {
    id: "run",
    title: "Start reconstruction and confirm its published result from the synthetic orbit or imported photos",
    async run(state) {
      if (source !== "import") {
        await state.session?.close();
        state.session = await openSession(state.browser, { example: "synthetic-orbit" });
      }
      must(state.session, "--source import needs the import step");
      await state.session.page.waitForTimeout(3000);
      state.empty = await modelPicture(state.session);
      return reconstruct(state.session);
    },
  },
  {
    id: "run-tasks",
    title: "Start with the Tasks panel open through every stage",
    async run(state) {
      await state.session?.close();
      state.session = await openSession(state.browser, { example: "synthetic-orbit" });
      return reconstruct(state.session, { watch: watched.length ? watched : ["os.task-manager"], finalize: false });
    },
  },
  {
    id: "results",
    needs: "run",
    title: "Results panel counts after Finalize",
    async run(state) {
      const text = (state.results = await results(state.session));
      must(!/: (none|keine)/.test(text.replace(/(Geo products|Geoprodukte): (none|keine\w*)/i, "")), `missing products: ${text}`);
      return { results: text };
    },
  },
  {
    id: "point-quality",
    needs: "run",
    title: "Published sparse point quality selects both legends and restores photograph colours",
    async run(state) {
      const { session } = state, { page } = session;
      await session.show("remodeling.results");
      const sparseText = await page.locator("[id$=\"remodeling-results.sparse\"]").filter({ visible: true }).first().innerText();
      const match = /(?:Sparse point cloud|Dünne Punktwolke):\s*(\d+)/u.exec(sparseText);
      must(match, `missing sparse count: ${sparseText}`);
      const sparse = Number(match[1]);
      await foldPanels(session);
      const select = page.getByRole("combobox", { name: /^(?:Point colours|Punktfarben)$/u }).first();
      await select.waitFor({ state: "visible", timeout: 15000 });
      const german = await page.getByRole("combobox", { name: "Punktfarben", exact: true }).first().isVisible();
      const original = german ? "Wie fotografiert" : "As photographed";
      must((await select.innerText()).includes(original), `unexpected initial point colours: ${await select.innerText()}`);
      const legend = page.locator("[id$=\"remodeling-model.point-legend\"]").filter({ visible: true }).first();
      const selectOption = async name => {
        await select.click();
        await page.getByRole("option", { name, exact: true }).first().click({ timeout: 15000 });
        await session.idle({ quiet: 4, timeout: 120 });
        must((await select.innerText()).includes(name), `point colours did not select ${name}`);
      };
      const bins = {};
      for (const [kind, label] of [["error", german ? "Rückprojektionsfehler" : "Reprojection error"], ["views", german ? "Anzahl Bilder" : "Number of pictures"]]) {
        await selectOption(label);
        await legend.waitFor({ state: "visible", timeout: 15000 });
        bins[kind] = pointQualityCounts(await legend.innerText(), sparse, kind);
      }
      await selectOption(original);
      must((await select.innerText()).includes(original), "the original point colours were not restored");
      must(!(await legend.isVisible()), "the quality legend remains after restoring photograph colours");
      return { sparse, bins };
    },
  },
  {
    id: "model-window",
    needs: "run",
    title: "Model window draws the mesh, no progress left, also after close and reopen",
    async run(state) {
      const { session } = state;
      must((await session.page.locator("progress").count()) === 0, "a progress bar is left");
      const drawn = await changedShare(session, state.empty, await modelPicture(session));
      must(drawn > 0.02, `the Model window shows ${(drawn * 100).toFixed(2)} % changed pixels against the empty grid`);
      await session.page.locator('[data-slot="mode-dock-tab-close"]').first().click();
      await session.page.waitForTimeout(2000);
      await session.healthy();
      await foldPanels(session);
      await session.panel("ui.menuBar.window").click();
      await session.page.locator('[id="window.remodeling-main"]').click();
      await session.idle({ quiet: 4, timeout: 180 });
      const reopened = await changedShare(session, state.empty, await modelPicture(session));
      must(reopened > 0.02, `the reopened Model window shows ${(reopened * 100).toFixed(2)} % changed pixels against the empty grid`);
      return { drawnShare: drawn, reopenedShare: reopened };
    },
  },
  {
    id: "export-mesh-fresh",
    needs: "run",
    title: "Export Mesh from the finalized result before undo and redo",
    async run(state) {
      return exportReconstructionMesh(state.session, "fresh-reconstruction.glb");
    },
  },
  {
    id: "undo-redo",
    needs: "run",
    title: "Undo removes the reconstruction, Redo brings the same counts back",
    async run(state) {
      const before = await results(state.session);
      await menu(state.session, "edit", "undo");
      await state.session.idle({ quiet: 4, timeout: 180 });
      const undone = await results(state.session);
      must(undone !== before, "Undo changed nothing in Results");
      await menu(state.session, "edit", "redo");
      await state.session.idle({ quiet: 4, timeout: 180 });
      const redone = await results(state.session);
      must(redone === before, `Redo differs: ${redone} instead of ${before}`);
      return { before, undone };
    },
  },
  {
    id: "save-reconstruction",
    needs: "run",
    title: "browser autosave accepts the finalized 36-photo reconstruction",
    async run(state) {
      const { session } = state;
      await session.idle({ quiet: 5, timeout: 120 });
      await waitForBrowserDocumentSavedV1(session);
      return { status: "saved" };
    },
  },
  {
    id: "export-mesh",
    needs: "run",
    title: "Export Mesh and parse the GLB",
    async run(state) {
      const exported = await exportReconstructionMesh(state.session, undefined, Boolean(state.authoredManifest));
      state.reconstructionExport = exported.witness;
      return exported;
    },
  },
  {
    id: "document",
    needs: "run",
    title: "Download the saved document backup and reopen all results in a fresh page",
    async run(state) {
      const before = await results(state.session);
      await waitForBrowserDocumentSavedV1(state.session);
      const file = await saveCurrentBrowserDocumentV1(state.session, join(out, "reconstruction-backup.semio-document"), 120000);
      const bytes = readFileSync(file).length;
      must(bytes > 0, "the browser backup is empty");
      const fresh = await openSession(state.browser);
      try {
        const empty = await results(fresh);
        must(empty !== before, `the fresh page already shows the counts, so an import would prove nothing: ${empty}`);
        await watchRefusals(fresh.page);
        await openBrowserDocumentFileV1(fresh, file, 600000);
        const deadline = Date.now() + 600000;
        let after = empty;
        while (after !== before && Date.now() < deadline) {
          await mustNotRefuse(fresh.page);
          await fresh.idle({ quiet: 8, timeout: 600 });
          await mustNotRefuse(fresh.page);
          after = await results(fresh);
        }
        must(after === before, `after import into a fresh page: ${after} instead of ${before}`);
        await fresh.healthy();
        await mustNotRefuse(fresh.page);
        let importedExport;
        if (state.authoredManifest) {
          importedExport = (await exportReconstructionMesh(fresh, "reconstruction-imported.glb", true)).witness;
          must(sameReconstructionWitnessV1(state.reconstructionExport, importedExport), "Imported reconstruction exported different geometry or an invalid texture");
        }
        return { file, bytes, results: after, importedExport };
      } catch (error) {
        state.secondaryFailure = await secondaryFailureEvidence(fresh);
        throw error;
      } finally {
        const screenshot = join(out, "document-imported.png");
        try {
          await fresh.page.screenshot({ path: screenshot });
          if (state.secondaryFailure) state.secondaryFailure.screenshot = screenshot;
        } catch (error) {
          if (state.secondaryFailure) state.secondaryFailure.screenshotError = String(error);
        }
        try { await fresh.close(); }
        catch (error) {
          if (!state.secondaryFailure) throw error;
          state.secondaryFailure.closeError = String(error);
        }
      }
    },
  },
  {
    id: "soak",
    title: "import, Undo and panel switching repeated (--soak-seconds, default 300)",
    async run(state) {
      await state.session?.close();
      const session = (state.session = await openSession(state.browser));
      const started = Date.now();
      let rounds = 0;
      while (Date.now() - started < soakSeconds * 1000) {
        try {
          await session.show("remodeling.media");
          await session.importFiles("Import photos", orbitFrames.slice(0, 8));
          await session.idle({ quiet: 4, timeout: 600 });
          await menu(session, "edit", "undo");
          await session.idle({ quiet: 3, timeout: 300 });
          await togglePanels(session);
        } catch (error) {
          throw new Failure(`round ${rounds + 1} after ${((Date.now() - started) / 1000).toFixed(0)} s: ${error.message}`);
        }
        rounds++;
      }
      return { rounds, seconds: (Date.now() - started) / 1000 };
    },
  },
  {
    id: "video",
    repeats: 3,
    title: "a recorded orbit video (first second still) imports and reconstructs 36 cameras",
    async run(state) {
      await state.session?.close();
      state.session = await openSession(state.browser);
      const video = await recordVideo(state.session);
      const imported = await importInto(state, "Import video", [video]);
      const run = await reconstruct(state.session);
      const text = await results(state.session);
      must(/\b36\b/.test(text), `not 36 cameras: ${text}`);
      return { video, imported, ...run, results: text };
    },
  },
  {
    id: "sizes",
    title: "several photo sizes including a 12 MP JPEG",
    async run(state) {
      await state.session?.close();
      state.session = await openSession(state.browser);
      const sets = [
        [320, 240, "image/png", "png"],
        [1920, 1440, "image/jpeg", "jpg"],
        [4032, 3024, "image/jpeg", "jpg"],
      ];
      const made = [];
      for (const [width, height, type, extension] of sets) made.push(await paint(state.session, [0, 1, 2].map(frame => ({ width, height, type, frame, name: `size-${width}x${height}-${frame}.${extension}` }))));
      const rows = [];
      for (const [index, files] of made.entries()) rows.push({ size: sets[index].slice(0, 2).join("×"), ...(await importInto(state, "Import photos", files)) });
      return { rows };
    },
  },
  {
    id: "unusable",
    title: "8 unrelated pictures end with a readable reason",
    async run(state) {
      await state.session?.close();
      state.session = await openSession(state.browser);
      const files = await paint(state.session, Array.from({ length: 8 }, (_, index) => ({ width: 640, height: 480, type: "image/png", seed: 1000 + index * 77, name: `unrelated-${index}.png` })));
      await importInto(state, "Import photos", files);
      const run = await reconstruct(state.session, { finalize: false, timeout: 600 });
      const text = await state.session.text();
      must(/fail|not enough|too few|no .*(match|camera)|could not|cannot/i.test(text), `no readable reason: ${run.statusAfter}`);
      must(!/\{\d+\}|[a-z]+\.[a-z-]+\.[a-z-]+/.test(run.statusAfter), `raw placeholders or codes in the reason: ${run.statusAfter}`);
      return { statusAfter: run.statusAfter };
    },
  },
  {
    id: "viewer",
    title: "viewer role of synthetic-orbit",
    async run(state) {
      await state.session?.close();
      const session = (state.session = await openSession(state.browser, { example: "synthetic-orbit" }));
      await session.panel("playground.navbar.roles.viewer").click();
      await session.idle({ quiet: 5, timeout: 180 });
      must((await session.page.locator("canvas").count()) > 0, "the viewer has no canvas");
      must((await session.page.getByText("Import photos", { exact: true }).count()) === 0, "the viewer offers an import");
      return { text: (await session.text()).slice(0, 400) };
    },
  },
  {
    id: "german",
    title: "a German browser shows the German shell and Run panel",
    async run(state) {
      await state.session?.close();
      const session = (state.session = await openSession(state.browser, { locale: "de-DE" }));
      await session.show("remodeling.run");
      const text = await session.idle({ quiet: 4, timeout: 180 });
      must(text.includes("Zuerst Fotos oder ein Video importieren"), `no German run blocker: ${text.slice(0, 500)}`);
      return { text: text.slice(0, 400) };
    },
  },
];

steps.push(...toolSteps({ openSession, foldPanels, menu, download, results, reconstruct, modelPicture, changedShare, paint, orbitFrames, must, out, repo }));
steps.push(...shellSteps({ paint, orbitFrames, must, out, repo, base, reconstruct, modelPicture, changedShare, download, readGlb, watchRefusals, mustNotRefuse, menu, exportReconstructionMesh, sameReconstructionWitnessV1 }));
steps.push(...[
  ["authored-download-500", "500", "en-US", "an authored site recovers after a core download answers 500"],
  ["authored-download-corrupt", "corrupt", "de-DE", "an authored site recovers after a split core part fails its checksum"],
].map(([id, mode, locale, title]) => ({
  id, title, optional: true,
  async run(state) {
    must(state.authoredManifest, "Core download recovery needs a receipt-verified authored site");
    await state.session?.close();
    state.session = null;
    return runLocalRecoveryV1({ browser: state.browser, base, manifest: state.authoredManifest, mode, locale, screenshot: join(out, `${id}.png`) });
  },
})));

/** ▶️ Runs the selected steps (with the steps they continue from) and writes the report. */
export async function runJourney(selected) {
  const maxRepeats = Number(option("max-repeats", Number.MAX_SAFE_INTEGER));
  must(Number.isSafeInteger(maxRepeats) && maxRepeats > 0, "--max-repeats requires a positive integer");
  mkdirSync(out, { recursive: true });
  const auditPath = option("authored-site-audit");
  must(!process.argv.includes("--authored-site-audit") || (auditPath && !auditPath.startsWith("--")), "Supply the authored-site audit path");
  let audit;
  if (auditPath !== undefined) {
    must(!process.argv.includes("--packed") && option("url"), "Authored-site verification requires its explicit loopback origin and no --packed flag");
    audit = readAuthoredSiteAuditV1(auditPath, process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256);
  }
  const stopServer = audit ? () => {} : await ensureServer();
  let authoredManifest;
  const core = await (audit ? checkAuthoredSitePinsV1(base, audit).then(manifest => {
    authoredManifest = manifest;
    return { ...audit.core, candidateReceiptSha256: audit.candidateReceiptSha256, runtimeManifestSha256: audit.runtimeManifestSha256 };
  }) : servedCore()).catch(error => {
    stopServer();
    throw error;
  });
  const wanted = new Set(selected);
  for (const step of [...steps].reverse()) if (wanted.has(step.id) && step.needs) wanted.add(step.needs);
  const engine = option("browser", "chromium");
  const browserType = new Map([["chromium", chromium], ["firefox", firefox], ["webkit", webkit]]).get(engine);
  must(browserType, "--browser requires chromium, firefox or webkit");
  const launch = () => browserType.launch(browserType !== chromium ? {} : {
    channel: !audit && process.platform === "darwin" ? "chrome" : undefined,
    args: process.platform === "darwin" ? ["--use-angle=metal", "--enable-unsafe-swiftshader"] : ["--enable-unsafe-swiftshader"],
  });
  const state = { browser: await launch(), session: null, results: {}, authoredManifest };
  if (audit) {
    try { core.browserRoute = await observeAuthoredCore(state.browser, audit); }
    catch (error) { await state.browser.close().catch(() => {}); stopServer(); throw error; }
  }
  const report = { url: base, browser: engine, core, startedAt: new Date().toISOString(), steps: [], passed: false };
  const save = () => writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
  const runs = steps.filter(step => wanted.has(step.id)).flatMap(step => Array.from({ length: Math.min(step.repeats ?? 1, maxRepeats) }, (_, index) => ({ step, id: step.repeats ? `${step.id}#${index + 1}` : step.id })));
  for (const { step, id } of runs) {
    const row = { id, title: step.title, status: "running" };
    state.secondaryFailure = undefined;
    report.steps.push(row);
    save();
    if (!state.browser.isConnected()) [state.browser, state.session] = [await launch(), null];
    const failedNeed = step.needs && report.steps.find(other => other.id === step.needs)?.status !== "passed";
    const started = Date.now();
    const earlier = state.session, before = earlier?.console.length ?? 0;
    if (earlier) earlier.consoleStart = earlier.consoleCheckpoint ?? 0;
    try {
      if (failedNeed) {
        row.status = "skipped";
        row.reason = `${step.needs} did not pass`;
      } else {
        row.details = await step.run(state);
        await state.session?.healthy();
        row.status = "passed";
      }
    } catch (error) {
      row.status = "failed";
      row.reason = String(error.message ?? error).slice(0, 1500);
    }
    row.seconds = (Date.now() - started) / 1000;
    if (state.secondaryFailure) row.secondary = state.secondaryFailure;
    const marks = state.session && state.session !== earlier ? state.session.marks : {};
    if (marks.exampleSelection) row.exampleSelection = marks.exampleSelection;
    const trap = row.status === "failed" && marks.importStarted !== undefined ? state.session.console.find(entry => /original-turn|actor-trapped/.test(entry.text)) : undefined;
    if (trap) row.trap = { secondsAfterImportStart: trap.at - marks.importStarted, secondsAfterImportIdle: marks.idle === undefined ? null : trap.at - marks.idle, lastOpenedPanel: marks.panel ?? null, photos: marks.photos ?? 0 };
    if (state.session) {
      row.console = state.session.console.slice(state.session === earlier ? before : 0);
      if (process.env.SEMIO_REMODEL_TRACE_RUNTIME === "1") row.trace = state.session.console.filter(entry => entry.kind === "trace");
      row.screenshot = join(out, `${id}.png`);
      await state.session.page.screenshot({ path: row.screenshot }).catch(() => {});
      if (row.status === "failed") row.text = (await state.session.text().catch(() => "")).slice(0, 2000);
      if (state.session.lifecycle) row.lifecycle = state.session.lifecycle.slice();
      state.session.consoleCheckpoint = state.session.console.length;
    }
    console.log(`${row.status.toUpperCase()} ${id} ${row.seconds.toFixed(1)} s${row.reason ? ` — ${row.reason.slice(0, 600)}` : ""}`);
    save();
  }
  await state.browser.close().catch(() => {});
  if (audit) await checkAuthoredSitePinsV1(base, audit).catch(error => { report.authoredSiteVerificationError = String(error.message ?? error); });
  stopServer();
  report.passed = report.authoredSiteVerificationError === undefined && report.steps.every(row => row.status === "passed");
  save();
  console.log(`report ${join(out, "report.json")}`);
  return report;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  if (process.argv.includes("--list")) {
    for (const step of steps) console.log(`${step.id}\t${step.title}`);
    process.exit(0);
  }
  const selected = option("steps", steps.filter(step => !step.optional).map(step => step.id).join(",")).split(",");
  const unknown = selected.filter(id => !steps.some(step => step.id === id));
  if (unknown.length) {
    console.error(`unknown step ${unknown.join(", ")}`);
    process.exit(2);
  }
  process.exit((await runJourney(selected)).passed ? 0 : 1);
}
