import { waitLedger } from "./ledger-test-utils.mjs";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createServer } from "node:http";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { extname, isAbsolute, relative, resolve, sep } from "node:path";
import { chromium, webkit, firefox } from "playwright";
import { csvParse } from "d3-dsv";
import Ajv from "ajv";

const directory = resolve(process.argv[2] ?? "../acoustic.semio-tech.com");
const basename = "/acoustic/";
const assets = [ "index.html", "styles.css", "app.js", "coverage.worker.js", "specular.worker.js", "spectrum.worker.js", "analysis-export.worker.js",
  "scene.schema.json", "project.schema.json", "simulation.schema.json", "coverage.schema.json", "specular.schema.json", "modes.schema.json", "modes-request.schema.json", "mode-pressure.schema.json", "frequency-response.schema.json", "binaural-correlation.schema.json", "journal.schema.json", "offline.js" ];
let online = true;
let edition;
const initialHtml = await readFile(resolve(directory, "index.html"), "utf8");
const initialWorker = await readFile(resolve(directory, "acoustic-sw.js"), "utf8");
const updatedHtml = initialHtml.replace("<title>Semio Acoustic</title>", "<title>Semio Acoustic Next</title>");
const workerEnd = initialWorker.indexOf("\n");
const workerBody = initialWorker.slice(workerEnd + 1);
function workerFor(html) {
  const release = JSON.parse(initialWorker.slice("const release = ".length, workerEnd - 1));
  release.assets.find((asset) => asset.path === "./index.html").integrity = "sha256-" + createHash("sha256").update(html).digest("base64");
  release.version = createHash("sha256").update(workerBody).update(JSON.stringify(release.assets)).digest("hex");
  return "const release = " + JSON.stringify(release) + ";\n" + workerBody;
}
const updatedWorker = workerFor(updatedHtml);
const mismatchedWorker = workerFor(updatedHtml.replace("Acoustic Next", "Acoustic Broken"));
let rejectedRequests = [];
const server = createServer(async (request, response) => {
  const { pathname } = new URL(request.url, "http://localhost");
  if (!online) {
    rejectedRequests.push(pathname);
    response.destroy();
    return;
  }
  try {
    if (!pathname.startsWith(basename)) throw Error("Outside the site");
    const file = resolve(directory, "." + decodeURIComponent(pathname.slice(basename.length - 1)));
    const local = relative(directory, file);
    if (local === ".." || local.startsWith(".." + sep) || isAbsolute(local)) throw Error("Outside the site");
    const path = local === "" ? resolve(directory, "index.html") : file;
    response.setHeader("Content-Type", { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json" }[extname(path)] ?? "application/octet-stream");
    if (edition && local === "acoustic-sw.js") {
      response.end(edition === "ready" ? updatedWorker : mismatchedWorker);
    } else if (edition === "ready" && local === "index.html") {
      response.end(updatedHtml);
    } else {
      response.end(await readFile(path));
    }
  } catch {
    response.statusCode = 404;
    response.end();
  }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const url = "http://127.0.0.1:" + server.address().port + basename;

async function verify(name, launcher) {
  online = true;
  edition = undefined;
  rejectedRequests = [];
  const options = name === "chromium" ? { channel: "chromium", headless: true } : { headless: true };
  let browser;
  let firefoxHome;
  try {
    if (name === "firefox" && process.platform === "darwin") {
      const generated = new URL("./🗑️generated/", import.meta.url);
      await mkdir(generated, { recursive: true });
      firefoxHome = await mkdtemp(new URL("firefox-offline-", generated));
      options.env = { ...process.env, CFFIXED_USER_HOME: firefoxHome };
    }
    browser = await launcher.launch(options);
    const context = await browser.newContext({ locale: "en" });
    context.setDefaultTimeout(7500);
    const page = await context.newPage();
    await page.goto(url);
    await page.waitForFunction(() => navigator.serviceWorker.controller !== null);
    const cached = await page.evaluate(async () => {
      const prefix = "semio-acoustic-shell:" + new URL("./", location.href).href + ":";
      const names = (await caches.keys()).filter((name) => name.startsWith(prefix));
      if (names.length !== 1) return [];
      return (await (await caches.open(names[0])).keys()).map((request) => new URL(request.url).pathname.split("/").at(-1)).sort();
    });
    assert.deepEqual(cached, assets.toSorted());

    async function setWidth(width) {
      const input = page.locator('[data-path="room.width"]');
      await input.fill(String(width));
      await input.dispatchEvent("change");
      await page.waitForFunction((wanted) => {
        const request = indexedDB.open("semio-acoustic-room");
        return new Promise((done, reject) => {
          request.onerror = () => reject(request.error);
          request.onsuccess = () => {
            const db = request.result;
            const tx = db.transaction("ledger");
            const stored = tx.objectStore("ledger").get("semio-acoustic-room-journal");
            tx.oncomplete = () => db.close();
            stored.onsuccess = () => done(JSON.parse(stored.result ?? "null")?.events.at(-1)?.event?.change?.width === wanted);
            stored.onerror = () => reject(stored.error);
          };
        });
      }, width);
    }

    await setWidth(8);
    online = false;
    await page.reload({ waitUntil: "domcontentloaded" });
    await page.waitForFunction(() => document.querySelector('[data-path="room.width"]')?.value === "8");
    await setWidth(7);
    await page.locator("[data-air-absorption]").check();
    await waitLedger(page, record => record?.events.at(-1)?.event?.change?.airAbsorption === true, "offline air absorption change");
    await page.locator('[data-action="coverage-run"]').click();
    await page.locator("[data-coverage-cell]").first().waitFor();
    await page.locator('[data-action="specular-start"]').click();
    await page.locator("#specular-result tbody tr").first().waitFor();
    assert.equal(await page.locator("#specular-result tbody tr").count(), 7);

    await page.locator('[data-action="spectrum-start"]').click();
    await page.locator("[data-spectrum-inspect]").waitFor({ timeout: 30000 });
    assert.equal(await page.locator("[data-spectrum-row]").count(), 55);

    await page.locator('[data-action="iacc-start"]').click();
    await page.locator("[data-iacc-row]").first().waitFor({ timeout: 30000 });
    assert.equal(await page.locator("[data-iacc-row]").count(), 7);
    for (const [action, filename, frequency] of [
      ["specular-csv", "semio-acoustic-specular.csv", "frequency (Hz)"],
      ["iacc-csv", "semio-acoustic-interaural-correlation.csv", "frequency_hz"],
    ]) {
      const [bandExport] = await Promise.all([
        page.waitForEvent("download"),
        page.locator('[data-action="' + action + '"]').click(),
      ]);
      assert.equal(bandExport.suggestedFilename(), filename);
      const csv = Buffer.concat(await (await bandExport.createReadStream()).toArray()).toString("utf8");
      const bands = csvParse(csv).map(row => [row.band, row[frequency]]);
      assert.deepEqual(bands, [["broadband", ""], ...[125,250,500,1000,2000,4000].map(hz => ["octave", String(hz)])]);
    }


    const [download] = await Promise.all([
      page.waitForEvent("download"),
      page.locator('[data-action="csv"]').click(),
    ]);
    assert.equal(download.suggestedFilename(), "semio-acoustic-analysis.csv");
    const report = Buffer.concat(await (await download.createReadStream()).toArray()).toString("utf8");
    assert.equal(report.split("\r\n").length, 8);
    assert.match(report, /"Sabine RT60 \(s\)"/);

    const [json] = await Promise.all([
      page.waitForEvent("download"),
      page.locator('[data-action="analysis-json"]').click(),
    ]);
    assert.equal(json.suggestedFilename(), "semio-acoustic-analysis.json");
    const analysis = JSON.parse(Buffer.concat(await (await json.createReadStream()).toArray()).toString("utf8"));
    const validate = new Ajv().compile(JSON.parse(await readFile(resolve(directory, "simulation.schema.json"), "utf8")));
    assert.equal(validate(analysis), true, JSON.stringify(validate.errors));
    assert.equal(analysis.volume, 7 * 8 * 3);
    assert.equal(analysis.pairs.length, 1);
    assert.equal(analysis.pairs[0].sourceId, "source-1");
    assert.ok(analysis.schroederFrequencyHz > 0);
    const [prepared] = await Promise.all([
      page.waitForEvent("download"),
      page.locator('[data-action="csv-download"]').click(),
    ]);
    assert.equal(prepared.suggestedFilename(), json.suggestedFilename());
    assert.deepEqual(JSON.parse(Buffer.concat(await (await prepared.createReadStream()).toArray()).toString("utf8")), analysis);

    const waves = [];
    page.on("download", artifact => {
      if (artifact.suggestedFilename().endsWith(".wav")) waves.push(artifact.suggestedFilename());
    });
    await page.evaluate(() => {
      const Native = window.OfflineAudioContext ?? window.webkitOfflineAudioContext;
      const probe = window.impulseProbe = { started: 0, paths: 0, detached: 0 };
      window.OfflineAudioContext = function (...args) {
        const context = new Native(...args);
        const first = probe.started === 0;
        let release;
        const held = new Promise(resolve => { release = resolve; });
        if (first) {
          const panner = context.createPanner.bind(context);
          context.createPanner = () => {
            const node = panner();
            const disconnect = node.disconnect.bind(node);
            probe.paths++;
            node.disconnect = (...targets) => {
              disconnect(...targets);
              if (++probe.detached === probe.paths) release();
            };
            return node;
          };
        }
        const start = context.startRendering.bind(context);
        context.startRendering = () => {
          probe.started++;
          const output = start();
          return first ? Promise.all([output, held]).then(([rendered]) => rendered) : output;
        };
        return context;
      };
    });
    const wav = page.locator('[data-action="wav"]');
    await wav.click();
    await page.waitForFunction(() => window.impulseProbe.started === 1);
    await wav.click();
    await page.waitForFunction(() => window.impulseProbe.detached > 1 && window.impulseProbe.detached === window.impulseProbe.paths);
    await page.locator('[data-select="mode"]').selectOption("direct");
    const [wave] = await Promise.all([page.waitForEvent("download"), wav.click()]);
    assert.equal(wave.suggestedFilename(), "semio-impulse-response.wav");
    const pcm = Buffer.concat(await (await wave.createReadStream()).toArray());
    assert.equal(pcm.toString("ascii", 0, 4), "RIFF");
    assert.equal(pcm.readUInt16LE(22), 2);
    assert.ok(pcm.subarray(44).some(value => value !== 0), "the replacement response has nonzero binaural audio");
    assert.equal(await page.evaluate(() => window.impulseProbe.started), 2);
    assert.deepEqual(waves, ["semio-impulse-response.wav"], "the cancelled render published no file");

    const peer = await context.newPage();
    await peer.goto(url + "?offline");
    await peer.waitForFunction(() => document.querySelector('[data-path="room.width"]')?.value === "7");
    await peer.waitForFunction(() => document.querySelector("[data-air-absorption]")?.checked === true);
    assert.ok(!rejectedRequests.some((file) => assets.some((asset) => file.endsWith("/" + asset))));
    assert.equal(await peer.evaluate(() => fetch("../private.json").then(() => false, () => true)), true);
    assert.ok(rejectedRequests.includes("/private.json"));
    online = true;
    const relatedCaches = () => caches.keys().then((names) => names.filter((cache) => cache.startsWith("semio-acoustic-shell:")));
    const originalCache = (await page.evaluate(relatedCaches))[0];
    const update = () => page.evaluate(async () => {
      const registration = await navigator.serviceWorker.getRegistration();
      let worker, updated, watch, inspect, deadline;
      const observed = new Promise((done, reject) => {
        inspect = () => {
          if (worker?.state === "installed" || worker?.state === "redundant") done(worker.state);
        };
        watch = () => {
          if (!worker) {
            worker = updated?.installing ?? registration.installing ?? updated?.waiting ?? registration.waiting;
            worker?.addEventListener("statechange", inspect);
          }
          inspect();
        };
        registration.addEventListener("updatefound", watch);
        watch();
        deadline = setTimeout(() => reject(new Error(
          `Service worker update did not settle (worker ${worker?.state}, installing ${registration.installing?.state}, waiting ${registration.waiting?.state}).`,
        )), 8000);
      });
      const refresh = setInterval(watch, 50);
      try {
        const request = (async () => {
          for (let attempt = 0; attempt < 3 && !worker; attempt++) {
            updated = await registration.update();
            watch();
            if (!worker && attempt < 2) await new Promise(resolve => setTimeout(resolve, 150));
          }
        })();
        const [state] = await Promise.all([observed, request]);
        return state;
      } finally {
        clearTimeout(deadline);
        clearInterval(refresh);
        registration.removeEventListener("updatefound", watch);
        worker?.removeEventListener("statechange", inspect);
      }
    });
    edition = "mismatch";
    assert.equal(await update(), "redundant", "a mixed release must fail integrity validation");
    assert.deepEqual(await page.evaluate(relatedCaches), [originalCache]);
    edition = undefined;
    await page.reload({ waitUntil: "domcontentloaded" });
    assert.equal(await page.title(), "Semio Acoustic");
    edition = "ready";
    assert.equal(await update(), "installed");
    assert.equal(await page.title(), "Semio Acoustic", "the previous release still owns open pages");
    await page.close();
    await peer.close();
    const upgraded = await context.newPage();
    await upgraded.goto(url);
    await upgraded.waitForFunction(() => document.querySelector('[data-path="room.width"]')?.value === "7");
    await upgraded.waitForFunction(async (previous) => {
      const names = (await caches.keys()).filter((cache) => cache.startsWith("semio-acoustic-shell:"));
      return names.length === 1 && names[0] !== previous && navigator.serviceWorker.controller !== null;
    }, originalCache);
    assert.equal(await upgraded.title(), "Semio Acoustic Next");
    console.log(JSON.stringify({ browser: name, offlineReload: true, offlineRoomEdit: true, offlineAirAbsorption: true, offlineWorkers: 4, offlineAnalysisExport: true, offlineBandExports: true, offlineCorrelation: true, safeUpdate: true }));
  } finally {
    try { await browser?.close(); }
    finally {
      if (firefoxHome) {
        execFileSync("chmod", ["-RN", firefoxHome]);
        await rm(firefoxHome, { recursive: true, force: true });
      }
    }
  }
}

try {
  const browsers = { chromium, webkit, firefox };
  const names = process.env.ACOUSTIC_OFFLINE_BROWSER ? [process.env.ACOUSTIC_OFFLINE_BROWSER] : ["chromium", "webkit"];
  for (const name of names) {
    if (!browsers[name]) throw new Error("Unknown browser " + name);
    await verify(name, browsers[name]);
  }
} finally { await new Promise((done) => server.close(done)); }
