/** 🗂️ Measures the captured backup through the browser's real saved-document list. */
import { archive, assert, documentId, expected, expectedCore, verifyArchive } from "./📦️captured-reconstruction.mjs";
import { openSession, orbitFrames, runJourney, steps } from "./📜️journey.mjs";
import { secondaryFailureEvidence } from "./📜️secondary-evidence.mjs";

const releaseHorizonMs = 60000;
const name = "Captured 36-photo reconstruction";
const database = "semio-browser-documents";
const band = "[data-semio-browser-documents]";
const cover = "[data-semio-browser-document-opening]";
const identity = await verifyArchive();
const args = process.argv.slice(2);
const deadlineOption = args.indexOf("--diagnostic-ms");
const limitMs = deadlineOption === -1 ? 240000 : Number(args[deadlineOption + 1]);
assert(Number.isSafeInteger(limitMs) && limitMs >= releaseHorizonMs && limitMs <= 600000,
  "diagnostic horizon must be between 60 and 600 seconds");

async function seed(page) {
  const url = new URL("/.semio-captured-backup-probe", page.url()).href;
  const handler = route => route.fulfill({ path: archive, contentType: "application/octet-stream" });
  await page.route(url, handler);
  try {
    return await page.evaluate(async ({ url, database, documentId, name, identity }) => {
      const response = await fetch(url);
      if (!response.ok) throw new Error(`archive transfer returned ${response.status}`);
      const bytes = await response.arrayBuffer();
      const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
      const hex = [...hash].map(byte => byte.toString(16).padStart(2, "0")).join("");
      if (bytes.byteLength !== identity.bytes || hex !== identity.sha256) throw new Error("browser seed archive identity changed");
      const read = request => new Promise((resolve, reject) => {
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      const db = await read(indexedDB.open(database));
      try {
        const existing = await read(db.transaction("heads").objectStore("heads").getAll());
        const paths = [...new Set(existing.filter(row => row.path.includes("/autosave/") && row.path.includes("remodel")).map(row => row.path))];
        if (paths.length !== 1) throw new Error(`expected one existing Remodel autosave folder, found ${paths.length}`);
        const [path] = paths, key = `${path}\n${documentId}`;
        if (existing.some(row => row.key === key)) throw new Error("captured project already exists in the fresh browser context");
        const current = existing.find(row => row.path === path);
        const tx = db.transaction(["heads", "archives", "events"], "readwrite", { durability: "strict" });
        await new Promise((resolve, reject) => {
          tx.oncomplete = resolve;
          tx.onabort = () => reject(tx.error);
          tx.objectStore("heads").add({ key, path, documentId, format: current.format, bytes: bytes.byteLength, savedAtMs: Date.now() });
          tx.objectStore("archives").add(new Uint8Array(bytes), key);
          tx.objectStore("events").add({ kind: "renamed", key, name, atMs: Date.now() });
        });
        const channel = new BroadcastChannel(database);
        channel.postMessage({ kind: "changed", key });
        channel.close();
        return { path, documentId, bytes: bytes.byteLength, sha256: hex };
      } finally {
        db.close();
      }
    }, { url, database, documentId, name, identity });
  } finally {
    await page.unroute(url, handler);
  }
}

async function savedHash(page, path) {
  return page.evaluate(async ({ path, documentId, database }) => {
    const request = indexedDB.open(database);
    const db = await new Promise((resolve, reject) => {
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    try {
      const load = db.transaction("archives").objectStore("archives").get(`${path}\n${documentId}`);
      const bytes = await new Promise((resolve, reject) => {
        load.onsuccess = () => resolve(load.result);
        load.onerror = () => reject(load.error);
      });
      if (!(bytes instanceof Uint8Array)) throw new Error("saved archive absent after cancellation");
      const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
      return { bytes: bytes.byteLength, sha256: [...hash].map(byte => byte.toString(16).padStart(2, "0")).join("") };
    } finally {
      db.close();
    }
  }, { path, documentId, database });
}

const sample = ({ band, cover }) => {
  const samples = window.__capturedMountedSamples = [];
  const observe = () => {
    const opening = document.querySelector(cover), bar = opening?.querySelector("progress");
    const value = {
      state: document.querySelector(band)?.getAttribute("data-semio-browser-documents") ?? null,
      opening: Boolean(opening),
      text: opening?.innerText?.replace(/\s+/gu, " ").trim().slice(0, 256) ?? "",
      progress: bar?.getAttribute("value") ?? null,
    };
    const now = Math.round(performance.now()), previous = samples.at(-1);
    const phaseChanged = previous === undefined || previous.value.state !== value.state || previous.value.opening !== value.opening || (previous.value.progress === null) !== (value.progress === null);
    if (!phaseChanged && (now - previous.ms < 1000 || JSON.stringify(previous.value) === JSON.stringify(value))) return;
    if (samples.length === 512) samples.splice(16, 1);
    samples.push({ ms: now, value });
  };
  new MutationObserver(observe).observe(document, { subtree: true, childList: true, attributes: true, characterData: true });
  addEventListener("DOMContentLoaded", observe, { once: true });
};

if (args.includes("--check")) {
  console.log(JSON.stringify({ documentId, identity, releaseHorizonMs, diagnosticHorizonMs: limitMs }));
} else {
  assert(["--url", "--published", "--packed", "--out"].every(arg => args.includes(arg)), "supply --url, --published, --packed and --out");
  const comparison = args.indexOf("--comparison-core");
  const core = comparison === -1 ? expectedCore : args[comparison + 1];
  assert(/^[0-9a-f]{64}$/u.test(core ?? "") && process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256 === core,
    "expected core SHA must identify the original candidate or the explicitly pinned comparison");
  const cancelling = process.argv.includes("--cancel-after-work");
  const step = cancelling ? "captured-mounted-backup-cancel" : "captured-mounted-backup";
  steps.push({
    id: step,
    title: cancelling ? "Cancel the captured backup after visible replay work" : "Open the named captured backup from the real browser saved-document list",
    async run(state) {
      const session = state.session = await openSession(state.browser);
      const { page } = session;
      const native = [];
      page.on("console", message => {
        const line = message.text();
        if (/SEMIO_ARCHIVE_(?:INITIALIZER_)?DIAG|document load stalled|document load watchdog/u.test(line) && native.length < 128) {
          native.push({ seconds: session.now(), line: line.slice(0, 2048) });
        }
      });
      let seeded;
      let started;
      try {
        await session.show("remodeling.media");
        await session.importFiles("Import photos", orbitFrames.slice(0, 1));
        await session.awaitPhotos(1, 60);
        await page.locator(`${band}[data-semio-browser-documents="saved"]`).waitFor({ state: "visible", timeout: 60000 });
        seeded = await seed(page);
        console.log(`mounted backup staged ${seeded.bytes} verified bytes`);
        await page.addInitScript(sample, { band, cover });
        await page.locator(`${band} [data-semio-browser-document-action="list"]`).click();
        const row = page.locator(`${band} [data-semio-browser-document="${documentId}"]`);
        await row.getByText(name, { exact: true }).waitFor({ state: "visible", timeout: 15000 });
        started = Date.now();
        await row.locator('[data-semio-browser-document-action="open"]').click({ noWaitAfter: true });
        console.log("mounted backup opened from saved-document list");
        if (cancelling) {
          const overlay = page.locator(cover);
          const work = overlay.getByRole("status").filter({ hasText: /[1-9][\d,]* work units/ });
          await work.waitFor({ state: "visible", timeout: 60000 });
          const activity = await work.innerText();
          assert(await overlay.getByRole("progressbar").getAttribute("value") === null, "native replay advertised an unknown maximum as a percentage");
          let historyStatus;
          if (args.includes("--check-history-status")) {
            const history = page.getByText(/^Loading document: [1-9][\d,]* work units processed$/u).first();
            await history.waitFor({ state: "visible", timeout: 15000 });
            historyStatus = await history.innerText();
          }
          await overlay.locator('[data-semio-browser-document-action="cancel-opening"]').click();
          await overlay.waitFor({ state: "hidden", timeout: 15000 });
          const retained = await savedHash(page, seeded.path);
          assert(retained.bytes === identity.bytes && retained.sha256 === identity.sha256, "cancelling changed the saved archive");
          return { seeded, activity, historyStatus, retained, elapsedMs: Date.now() - started, samples: await page.evaluate(() => window.__capturedMountedSamples) };
        }
        const deadline = started + limitMs;
        let unopenedSince;
        for (;;) {
          assert(Date.now() < deadline, `mounted backup not ready after ${limitMs} ms`);
          const status = await page.locator(band).getAttribute("data-semio-browser-documents", { timeout: 2000 }).catch(() => null);
          const opening = await page.locator(cover).isVisible().catch(() => true);
          if (status === "unopened") unopenedSince ??= Date.now();
          else unopenedSince = undefined;
          assert(unopenedSince === undefined || Date.now() - unopenedSince < 5000, "saved-document list reported unopened for five seconds");
          if (status === "saved" && !opening) {
            const samples = await page.evaluate(() => window.__capturedMountedSamples ?? []).catch(() => []);
            if (samples.some(row => row.value.opening)) break;
          }
          await page.waitForTimeout(500);
        }
        const openingMs = Date.now() - started;
        console.log(`mounted backup left the opening cover after ${openingMs} ms`);
        await session.show("remodeling.media");
        const media = await session.healthy();
        assert(/\b36 photos\b/u.test(media), "mounted backup does not show all 36 photos");
        await session.show("remodeling.results");
        const text = await session.idle({ quiet: 3, timeout: 30 });
        const start = text.indexOf("RESULTS"), end = text.indexOf(" Projection", start);
        const results = text.slice(start, end > start ? end : start + 500);
        assert(comparison === -1 ? results === expected : results.includes("102051 vertices, 159296 triangles") &&
          /Sparse point cloud:\s*1193\b/u.test(results) && /Dense point cloud:\s*67870\b/u.test(results) && /Trajectory:\s*36 poses\b/u.test(results),
        `mounted backup results differ: ${results}`);
        return { seeded, openingMs, releaseHorizonMs, releaseHorizonMet: openingMs <= releaseHorizonMs, results, native, samples: await page.evaluate(() => window.__capturedMountedSamples) };
      } catch (error) {
        state.secondaryFailure = await secondaryFailureEvidence(session);
        state.secondaryFailure.mountedBackup = { seeded, elapsedMs: started === undefined ? null : Date.now() - started, native, samples: await page.evaluate(() => window.__capturedMountedSamples ?? []).catch(() => []) };
        throw error;
      }
    },
  });
  process.exit((await runJourney([step])).passed ? 0 : 1);
}
