/** 🧭️ Live journey of the served remodel playground in a headless system Chrome: real file inputs, panel clicks, console watch.
 * A server that does not answer on the default address is started for the run and stopped after it (--keep-server keeps it).
 * Usage: bun <this file> [--steps a,b] [--url http://127.0.0.1:60345/] [--out <dir>] [--list] [--panels tasks,tool-runs] [--soak-seconds 300] [--source example|import]
 * Writes <out>/report.json and one screenshot per step; exit 0 only when every selected step passed. Needs no Cargo. */
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { mkdirSync, readFileSync, writeFileSync, existsSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { shellSteps } from "./📜️shell-steps.mjs";
import { toolSteps } from "./📜️tools-steps.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const ticket = resolve(here, "..");
const repo = resolve(ticket, "../../../../../../..");
const copy = process.env.SEMIO_PLAYGROUND_COPY ?? `${process.env.HOME}/.rb/pg`;
const { chromium } = createRequire(`${copy}/package.json`)("@playwright/test");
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
  const page = await context.newPage();
  const console_ = [], started = Date.now();
  const record = (kind, value) => console_.push({ at: (Date.now() - started) / 1000, kind, text: String(value).slice(0, 1500) });
  page.on("console", message => {
    if (message.type() === "error" || trapWords.some(word => message.text().includes(word))) record(message.type(), message.text());
  });
  page.on("pageerror", error => record("pageerror", error.stack ?? error));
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
      const counted = /(\d+) (?:photos|Fotos)\b/.exec(text);
      if (counted) session.marks.photos = Number(counted[1]);
      for (const word of trapWords) must(!text.includes(word), `page shows "${word}": …${text.slice(Math.max(0, text.indexOf(word) - 80), text.indexOf(word) + 300)}…`);
      const bad = console_.filter(row => row.kind === "error" || row.kind === "pageerror" || trapWords.some(word => row.text.includes(word)));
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
  const folder = readdirSync(root).find(name => name.endsWith("remodel"));
  must(folder, `no published remodel module under ${root}`);
  const name = "semio_hub_remodel_component.core.wasm";
  const published = readFileSync(join(root, folder, name));
  const url = new URL(`/${encodeURIComponent("🔌️plugin-modules")}/${encodeURIComponent(folder)}/${name}`, base);
  const plain = await fetch(url);
  const packed = plain.ok ? undefined : await fetch(`${url}.gz.bin`);
  const response = packed?.ok ? new Response(packed.body.pipeThrough(new DecompressionStream("gzip"))) : plain;
  must(response.ok, `served core ${url} answers ${plain.status}`);
  const digest = bytes => createHash("sha256").update(bytes).digest("hex");
  const [served, built] = [digest(Buffer.from(await response.arrayBuffer())), digest(published)];
  must(served === built, `the server serves core ${served.slice(0, 16)}, the last build published ${built.slice(0, 16)}: restart it (sh 🐍️playground-serve.sh release)`);
  return { sha256: served, bytes: published.length };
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
  const pending = session.page.waitForEvent("download", { timeout: 180000 });
  await menu(session, "file", verb);
  const got = await pending;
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

/** 🏃️ Starts the run, records when each stage first shows, finalizes and waits for quiet. */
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
      if (stages.at(-1)?.stage !== running[1]) stages.push({ stage: running[1], index: Number(running[2]), at: (Date.now() - started) / 1000 });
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
  must(await button.isVisible(), `no Finalize after the run: ${out_.statusAfter}`);
  must(await button.isEnabled(), `Finalize is disabled after the run: ${out_.statusAfter}`);
  const finalizing = Date.now();
  await button.click();
  await session.idle({ quiet: 5, timeout: 600 });
  out_.finalizeSeconds = (Date.now() - finalizing) / 1000;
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
function readGlb(bytes) {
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
  must(images.some(image => image.signature === "89504e47" || image.signature.startsWith("ffd8")), "GLB has no texture image");
  return { vertices: positions, triangles: indices / 3, images, bytes: bytes.length };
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
      page.on("pageerror", error => record(error.stack ?? error));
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
    title: "Start → stages → Finalize on synthetic-orbit (--source import: on the imported photos)",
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
    id: "export-mesh",
    needs: "run",
    title: "Export Mesh and parse the GLB",
    async run(state) {
      const file = await download(state.session, "exportMediaFile");
      return { file: file.path, ...readGlb(file.bytes) };
    },
  },
  {
    id: "document",
    needs: "run",
    title: "Export Document → Import Document into a fresh page brings the counts there, without a refusal",
    async run(state) {
      const before = await results(state.session);
      const file = await download(state.session, "exportArtifactDocument");
      const fresh = await openSession(state.browser);
      try {
        const empty = await results(fresh);
        must(empty !== before, `the fresh page already shows the counts, so an import would prove nothing: ${empty}`);
        await watchRefusals(fresh.page);
        const chooser = fresh.page.waitForEvent("filechooser", { timeout: 60000 });
        await menu(fresh, "file", "importArtifactDocument");
        await (await chooser).setFiles(file.path);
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
        return { file: file.path, bytes: file.bytes.length, results: after };
      } finally {
        await fresh.page.screenshot({ path: join(out, "document-imported.png") }).catch(() => {});
        await fresh.close();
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
steps.push(...shellSteps({ paint, orbitFrames, must, out, repo, base, reconstruct, modelPicture, changedShare }));

/** ▶️ Runs the selected steps (with the steps they continue from) and writes the report. */
export async function runJourney(selected) {
  mkdirSync(out, { recursive: true });
  const stopServer = await ensureServer();
  const core = await servedCore().catch(error => {
    stopServer();
    throw error;
  });
  const wanted = new Set(selected);
  for (const step of [...steps].reverse()) if (wanted.has(step.id) && step.needs) wanted.add(step.needs);
  const launch = () => chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-unsafe-swiftshader"] });
  const state = { browser: await launch(), session: null, results: {} };
  const report = { url: base, core, startedAt: new Date().toISOString(), steps: [], passed: false };
  const save = () => writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
  const runs = steps.filter(step => wanted.has(step.id)).flatMap(step => Array.from({ length: step.repeats ?? 1 }, (_, index) => ({ step, id: step.repeats ? `${step.id}#${index + 1}` : step.id })));
  for (const { step, id } of runs) {
    const row = { id, title: step.title, status: "running" };
    report.steps.push(row);
    save();
    if (!state.browser.isConnected()) [state.browser, state.session] = [await launch(), null];
    const failedNeed = step.needs && report.steps.find(other => other.id === step.needs)?.status !== "passed";
    const started = Date.now();
    const earlier = state.session, before = earlier?.console.length ?? 0;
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
    const marks = state.session && state.session !== earlier ? state.session.marks : {};
    const trap = row.status === "failed" && marks.importStarted !== undefined ? state.session.console.find(entry => /original-turn|actor-trapped/.test(entry.text)) : undefined;
    if (trap) row.trap = { secondsAfterImportStart: trap.at - marks.importStarted, secondsAfterImportIdle: marks.idle === undefined ? null : trap.at - marks.idle, lastOpenedPanel: marks.panel ?? null, photos: marks.photos ?? 0 };
    if (state.session) {
      row.console = state.session.console.slice(state.session === earlier ? before : 0);
      row.screenshot = join(out, `${id}.png`);
      await state.session.page.screenshot({ path: row.screenshot }).catch(() => {});
      if (row.status === "failed") row.text = (await state.session.text().catch(() => "")).slice(0, 2000);
    }
    console.log(`${row.status.toUpperCase()} ${id} ${row.seconds.toFixed(1)} s${row.reason ? ` — ${row.reason.slice(0, 600)}` : ""}`);
    save();
  }
  await state.browser.close().catch(() => {});
  stopServer();
  report.passed = report.steps.every(row => row.status === "passed");
  save();
  console.log(`report ${join(out, "report.json")}`);
  return report;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  if (process.argv.includes("--list")) {
    for (const step of steps) console.log(`${step.id}\t${step.title}`);
    process.exit(0);
  }
  const selected = option("steps", steps.map(step => step.id).join(",")).split(",");
  const unknown = selected.filter(id => !steps.some(step => step.id === id));
  if (unknown.length) {
    console.error(`unknown step ${unknown.join(", ")}`);
    process.exit(2);
  }
  process.exit((await runJourney(selected)).passed ? 0 : 1);
}
