/** 📏️ From which size on a full JSON copy no longer imports: the first n shape objects of a copy, into a new document or an emptied one, with the raw console
 * lines of a refusal. usage: full-copy-edge-run.mjs <url> <copy.json> <sizes,> <example|new|emptied>   VERIFY_RELOAD=1 or FRESH_DUPLICATE=1 */
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { close, session, shape as shapeViewport, sleep } from "./checks-lib.mjs";

const [url, file, sizes = "100,200,300,400,500", into = "new"] = process.argv.slice(2);
const destinations = { example: "the fresh built-in example", new: "a new document", emptied: "an emptied document" };
assert.ok(Object.hasOwn(destinations, into), "Choose an import destination: example, new, or emptied");
const full = JSON.parse(readFileSync(file, "utf8"));
const freshDuplicate = process.env.FRESH_DUPLICATE === "1";
const verifyReload = freshDuplicate || process.env.VERIFY_RELOAD === "1";

async function storedArchive(page, documentId, capture = false) {
  return page.evaluate(async ({ documentId, capture }) => {
    const name = "semio-browser-documents";
    if (!(await indexedDB.databases()).some(database => database.name === name)) return null;
    const request = pending => new Promise((resolve, reject) => {
      pending.onsuccess = () => resolve(pending.result);
      pending.onerror = () => reject(pending.error);
    });
    const opening = indexedDB.open(name);
    opening.onupgradeneeded = () => opening.transaction.abort();
    const database = await request(opening);
    try {
      const heads = await request(database.transaction("heads", "readonly").objectStore("heads").getAll(undefined, 32));
      const { key } = heads.find(head => head.documentId === documentId) ?? {};
      if (!key) return null;
      const transaction = database.transaction(["heads", "archives"], "readonly");
      const [head, archive] = await Promise.all([
        request(transaction.objectStore("heads").get(key)),
        request(transaction.objectStore("archives").get(key)),
      ]);
      if (!head || !(archive instanceof Uint8Array)) return null;
      const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", archive));
      const metadata = { documentId, savedAtMs: head.savedAtMs, format: head.format, declaredBytes: head.bytes,
        bytes: archive.byteLength, sha256: Array.from(digest, byte => byte.toString(16).padStart(2, "0")).join("") };
      if (!capture) return metadata;
      const reader = new FileReader();
      const data = await new Promise((resolve, reject) => {
        reader.onload = () => resolve(reader.result);
        reader.onerror = () => reject(reader.error);
        reader.readAsDataURL(new Blob([archive], { type: "application/octet-stream" }));
      });
      return { ...metadata, data };
    } finally { database.close(); }
  }, { documentId, capture });
}

const openingState = page => page.evaluate(selector => {
  const gate = document.querySelector("[data-semio-document-opening]");
  const band = document.querySelector("[data-semio-browser-documents]");
  const host = document.querySelector(selector);
  return { opening: gate?.getAttribute("data-semio-document-opening") ?? null,
    label: gate?.querySelector("progress")?.getAttribute("aria-label") ?? null,
    detail: gate?.textContent?.trim().slice(0, 250) ?? null,
    save: band?.getAttribute("data-semio-browser-documents") ?? null,
    documentId: band?.querySelector('[data-semio-browser-document][aria-current="true"]')?.getAttribute("data-semio-browser-document") ?? null,
    scene: host?.hasAttribute("data-instances-json") ?? false };
}, shapeViewport);

async function currentSavedRow(page, timeout = 60000) {
  const band = page.locator("[data-semio-browser-documents]:visible").first();
  for (const deadline = Date.now() + timeout; ; await sleep(250)) {
    const state = await band.evaluateAll(([node]) => node?.getAttribute("data-semio-browser-documents") ?? null);
    if (state === "saved") break;
    if (state === "large" || state === "unavailable") throw new Error("The browser archive is " + state);
    if (Date.now() >= deadline) throw new Error("Browser archive did not reach saved state, last state " + state);
  }
  const list = band.locator('[data-semio-browser-document-action="list"]');
  if (await list.getAttribute("aria-expanded") !== "true") await list.click({ timeout: 5000 });
  const row = band.locator('[data-semio-browser-document][aria-current="true"]');
  await row.waitFor({ timeout: 10000 });
  return row.getAttribute("data-semio-browser-document");
}

async function duplicateFreshBatch(s, prior) {
  const { page } = s;
  const modifier = process.platform === "darwin" ? "Meta" : "Control";
  const menu = page.getByText(/^(Actions|Aktionen)$/u).first();
  const item = name => page.locator("[role^=menuitem]").filter({ hasText: name });
  const wanted = new Set(prior.map(object => object.id));
  const selectedAll = async timeout => {
    for (const deadline = Date.now() + timeout; Date.now() < deadline; await sleep(300)) {
      const selected = await s.selected();
      if (selected.length === wanted.size && new Set(selected).size === wanted.size && selected.every(id => wanted.has(id))) return true;
    }
    return false;
  };
  const viewport = page.locator(shapeViewport);
  const point = await viewport.evaluate(host => {
    const rect = host.getBoundingClientRect();
    const positions = [[0.56, 0.48], [0.65, 0.57], [0.48, 0.62]];
    for (const [horizontal, vertical] of positions) {
      const x = Math.round(rect.left + rect.width * horizontal);
      const y = Math.round(rect.top + rect.height * vertical);
      if (host.contains(document.elementFromPoint(x, y))) return { x, y };
    }
    return null;
  });
  assert.ok(point, "Could not hit the Shape viewport for Select All");
  await s.click(point.x, point.y);
  await page.keyboard.press(`${modifier}+a`);
  if (!await selectedAll(20000)) {
    await menu.click({ timeout: 10000 });
    await item(/^(?:Select All|Alles auswählen)\b/u).first().click({ timeout: 15000 });
    assert.ok(await selectedAll(40000), `Select All did not select the ${prior.length} expected IDs`);
  }
  console.log(`fresh stress selected ${prior.length} exact IDs`);
  const started = Date.now();
  await menu.click({ timeout: 10000 });
  await item(/(?<![\p{L}])(?:Duplicate Object|Objekt duplizieren)(?![\p{L}])/u).last().click({ timeout: 15000 });
  while (Date.now() - started < 180000 && !s.logs.some(line => /actor-trapped|guest-panic|page crashed/i.test(line))) {
    const snapshot = await s.snap();
    if (snapshot.length === prior.length * 2) {
      const ids = new Set(snapshot.map(object => object.id));
      assert.equal(ids.size, snapshot.length, "Duplicate returned repeated object IDs");
      assert.deepEqual(snapshot.filter(object => wanted.has(object.id)), prior, "Duplicate changed the prior objects");
      console.log(`fresh stress duplicate: ${prior.length} → ${snapshot.length} in ${((Date.now() - started) / 1000).toFixed(1)} s`);
      return snapshot;
    }
    await sleep(500);
  }
  throw new Error(`Duplicate did not finish for ${prior.length} selected objects`);
}

async function waitForChangedArchive(page, documentId, prior) {
  assert.equal(await currentSavedRow(page, 180000), documentId, "Duplicate changed the saved document ID");
  for (const deadline = Date.now() + 180000; Date.now() < deadline; await sleep(2000)) {
    const archive = await storedArchive(page, documentId);
    if (!archive || archive.sha256 === prior.sha256 || archive.savedAtMs < prior.savedAtMs) continue;
    assert.ok(archive.bytes > 0 && archive.bytes === archive.declaredBytes, "The updated archive is incomplete");
    assert.equal(await currentSavedRow(page, 180000), documentId, "Updated archive no longer belongs to the active saved row");
    return archive;
  }
  throw new Error("The saved shelf did not publish changed archive bytes after Duplicate");
}

for (const n of sizes.split(",").map(Number)) {
  const copy = structuredClone(full), shape = copy.models.find(m => m.id === "spatial.shape").semioModel;
  shape.elements = shape.elements.slice(0, n);
  const buffer = Buffer.from(JSON.stringify(copy)), s = await session(url), { page } = s, lines = [];
  let phase = "open a fresh browser document";
  page.on("console", message => {
    const value = message.text();
    if (["error", "warning"].includes(message.type()) || /import|original-media|fault|refus/i.test(value)) {
      const limit = /plugin[.]document-load[.]/.test(value) ? 4096 : 900;
      lines.push(value.replace(/\s+/g, " ").slice(0, limit));
    }
  });
  try {
    await s.open();
    if (into !== "example") {
      phase = "create a new document";
      await s.newDocument();
    }
    if (into === "emptied") { await s.click(20, 250); await page.keyboard.press("Meta+a"); await sleep(1000); await page.keyboard.press("Delete"); await s.until(x => x.length === 0, 30000); await sleep(3000); }
    await page.evaluate(() => {
      window.__said = [];
      new MutationObserver(() => {
        for (const node of document.querySelectorAll("[role=alert],[role=status]")) {
          if (node.closest("[data-semio-import-running]")) continue;
          const said = (node.innerText ?? "").replace(/\s+/g, " ").replace(/Close$/, "").trim();
          if (/copy\.json/.test(said) && !window.__said.includes(said)) window.__said.push(said);
        }
      }).observe(document.body, { subtree: true, childList: true, characterData: true });
    });
    const before = await s.count();
    phase = "open the Shape pane's import chooser";
    const panel = page.locator("#cad-play-shape");
    const search = panel.getByPlaceholder(/Search entries|Einträge suchen/u);
    if (!await search.isVisible()) {
      const toggle = panel.locator('[data-slot="window-engagement-overlay"] [data-slot="window-pane-chrome-toggle"]');
      await toggle.focus();
      await page.keyboard.press("Enter");
      await search.waitFor({ state: "visible", timeout: 5000 });
    }
    await search.fill("Import");
    const importButton = panel.getByRole("button", { name: /^(?:Import CAD File|CAD-Datei importieren)$/u });
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 20000 }), importButton.click({ timeout: 15000 })]);
    phase = "wait for the exact imported objects";
    lines.length = 0; const t0 = Date.now(); await chooser.setFiles({ name: "copy.json", mimeType: "application/json", buffer });
    let said = [], current = before;
    while (Date.now() - t0 < 300000 && current < before + n && !s.logs.some(line => /actor-trapped|page crashed/.test(line))) {
      said = await page.evaluate(() => window.__said);
      if (said.some(line => /could not|failed|cannot|at most|cancelled/i.test(line))) break;
      await sleep(1000);
      current = (await page.locator(shapeViewport).evaluateAll(([host]) => {
        const instances = host?.dataset.instancesJson;
        return instances ? JSON.parse(instances).length : null;
      })) ?? current;
    }
    said = await page.evaluate(() => window.__said);
    console.log(`${n} objects (${buffer.length} B) into ${destinations[into]}: ${before} → ${current} after ${Math.round((Date.now() - t0) / 1000)} s | said: ${said.join(" ; ") || "nothing"}`);
    if (current !== before + n) for (const line of lines.filter(l => /typed-operation|import-failed|fault/.test(l))) console.log(`   console: ${line}`);
    if (verifyReload) {
      assert.equal(current, before + n, `Import did not bring all ${n} objects`);
      let committed = await s.snap();
      assert.equal(new Set(committed.map(item => item.id)).size, current);
      phase = "confirm persisted browser archive";
      const documentId = await currentSavedRow(page);
      assert.ok(documentId, "The imported document has no active saved row");
      let stored = await storedArchive(page, documentId);
      assert.ok(stored && stored.bytes > 0 && stored.bytes === stored.declaredBytes, "The saved row has no complete archive");
      console.log("large drawing saved", JSON.stringify(stored));
      if (freshDuplicate) {
        for (const batch of [1, 2]) {
          phase = `duplicate batch ${batch} on the fresh drawing`;
          committed = await duplicateFreshBatch(s, committed);
          phase = `confirm the archive after duplicate batch ${batch}`;
          stored = await waitForChangedArchive(page, documentId, stored);
          console.log("fresh stress archive", JSON.stringify({ batch, objects: committed.length, ...stored }));
        }
      }
      const output = process.env.CAD_STRESS_ARCHIVE;
      if (output) {
        const witness = await storedArchive(page, documentId, true);
        assert.ok(witness?.data?.startsWith("data:application/octet-stream;base64,"), "The saved archive could not be read");
        const bytes = Buffer.from(witness.data.split(",", 2)[1], "base64");
        assert.equal(bytes.length, stored.bytes, "Saved archive changed before capture");
        assert.equal(createHash("sha256").update(bytes).digest("hex"), stored.sha256, "Saved archive changed before capture");
        writeFileSync(output, bytes);
        console.log("large drawing archive written", output);
      }
      phase = "reload the persisted drawing";
      const start = Date.now();
      await page.reload({ waitUntil: "domcontentloaded", timeout: 20000 });
      const expected = JSON.stringify(committed);
      let previous = null, restored = false;
      while (Date.now() - start < 240000 && !s.logs.some(line => /actor-trapped|guest-panic|page crashed/i.test(line))) {
        const state = await openingState(page);
        const transition = JSON.stringify({ ...state, detail: state.detail?.replace(/\b\d+\s*(?:seconds?|Sekunden?|s)\b/gu, "<elapsed>") });
        if (transition !== previous) {
          console.log("large drawing opening", JSON.stringify({ elapsedMs: Date.now() - start, ...state }));
          previous = transition;
        }
        if (state.opening === "failed") break;
        if (state.scene && JSON.stringify(await s.snap().catch(() => null)) === expected) {
          restored = true;
          break;
        }
        await sleep(1000);
      }
      assert.ok(restored, "Reload did not preserve the imported document");
      assert.equal(await currentSavedRow(page), documentId, "Reload selected a different saved document");
      const reloadedArchive = await storedArchive(page, documentId);
      assert.ok(reloadedArchive && reloadedArchive.bytes === reloadedArchive.declaredBytes, "Reloaded archive is incomplete");
      assert.equal(reloadedArchive.bytes, stored.bytes, "Reload changed the saved archive byte count");
      assert.equal(reloadedArchive.sha256, stored.sha256, "Reload changed the saved archive bytes");
      console.log("large drawing stored after reload", JSON.stringify(reloadedArchive));
      console.log(`   reload preserved ${committed.length} exact objects`);
    }
  } catch (error) {
    console.log(`${n}: NOT POSSIBLE: ${error.message.split("\n")[0].slice(0, 200)}`);
    const diagnostics = await Promise.allSettled([s.stopped(), page.locator('[role="status"], [role="alert"]').allTextContents()]);
    console.log("large drawing diagnostics", JSON.stringify({ phase, stopped: diagnostics[0].value,
      opening: await openingState(page).catch(() => null), status: diagnostics[1].value?.slice(-10), errors: s.logs.slice(-8), console: lines.slice(-8) }));
    process.exitCode = 1;
  } finally {
    await s.close();
  }
}
await close();
