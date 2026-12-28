/** 🗂️ Checks a packed CAD release through its public browser save and reopen lifecycle. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { close, session, shape } from "./production/checks-lib.mjs";

const [stage, release, ...flags] = process.argv.slice(2);
assert.ok(stage && /^[a-f0-9]{12}$/u.test(release), "Pass a packed stage and its exact 12-character release ID");
assert.ok(flags.every(flag => ["--static-only", "--window-camera", "--offline-edit"].includes(flag) || /^--core-sha256=[a-f0-9]{64}$/u.test(flag)), "Optional flags are --static-only, --window-camera, --offline-edit, and --core-sha256=<digest>");
const checkWindowCamera = flags.includes("--window-camera");
const expectedCore = flags.find(flag => flag.startsWith("--core-sha256="))?.slice("--core-sha256=".length);

const prefix = `/r/${release}/`;
const index = await readFile(join(stage, "index.html"), "utf8");
assert.ok(index.includes(prefix), "The root page does not select the expected release");
const indexSha256 = createHash("sha256").update(index).digest("hex");
const manifestBytes = await readFile(join(stage, "semio-site.json"));
const manifest = JSON.parse(manifestBytes);
assert.equal(manifest.release, release);
assert.equal(manifest.documentStorage, "application");
const core = manifest.files.find(file => /\/semio_hub_cad_component\.core\.wasm$/u.test(file.path));
assert.ok(core?.parts?.length && /^[a-f0-9]{64}$/u.test(core.sha256), "The manifest does not describe the CAD runtime core");
if (expectedCore) assert.equal(core.sha256, expectedCore, "The packed CAD core differs from the selected guest");
assert.ok(manifest.entries?.length, "The manifest does not describe an application entry");

const localAsset = pathname => {
  assert.ok(pathname.startsWith(prefix), `Asset is outside its versioned release: ${pathname}`);
  const segments = pathname.slice(1).split("/").map(decodeURIComponent);
  assert.ok(segments.every(segment => segment && segment !== "." && segment !== ".." && !/[\\/:\0]/u.test(segment)), `Invalid asset path: ${pathname}`);
  return resolve(stage, ...segments);
};

const assets = new Set(manifest.entries);
for (const entry of assets) assert.ok((await lstat(localAsset(entry))).isFile(), `Missing release entry ${entry}`);
for (const part of core.parts) {
  const location = localAsset(part.path);
  const stat = await lstat(location);
  assert.ok(stat.isFile());
  assert.equal(stat.size, part.bytes, `Wrong part length: ${part.path}`);
  const expected = /\/([a-f0-9]{64})\.[^/]+$/u.exec(part.path)?.[1];
  assert.ok(expected, `Part URL does not carry its digest: ${part.path}`);
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(location)) hash.update(chunk);
  assert.equal(hash.digest("hex"), expected, `Wrong part digest: ${part.path}`);
  assets.add(part.path);
}
const staticEvidence = { release, indexSha256, manifestSha256: createHash("sha256").update(manifestBytes).digest("hex"), coreSha256: core.sha256, coreParts: core.parts.length, entries: manifest.entries.length };
console.log(JSON.stringify({ phase: "packed assets verified", ...staticEvidence }));

if (!flags.includes("--static-only")) await browserSmoke();

async function browserSmoke() {
  const { server, origin } = await serveStaticSite(stage);
  const required = new Set([...assets].map(path => new URL(path, origin).pathname));
  let test;
  let phase = "open the packaged CAD editor";
  let navigating = false;
  let deadline;
  const results = { ...staticEvidence, origin, phases: [], runtime: [], network: [], navigationAborts: [] };
  const seen = new Map();
  const partPaths = core.parts.map(part => new URL(part.path, origin).pathname);
  const entryPaths = manifest.entries.map(entry => new URL(entry, origin).pathname);
  const httpFailures = new Set();
  const identity = url => { const { origin: host, pathname } = new URL(url); return host === origin ? pathname : host + pathname; };
  const recordHttpFailure = (requestPhase, path, status) => {
    const key = `${path}:${status}`;
    if (httpFailures.has(key)) return;
    httpFailures.add(key);
    results.network.push({ phase: requestPhase, path, status });
  };
  server.on("request", (request, response) => {
    const path = new URL(request.url, origin).pathname;
    const requestPhase = phase;
    response.once("finish", () => {
      const { statusCode } = response;
      if (request.method === "GET" && statusCode >= 200 && statusCode < 300 && !seen.has(path)) seen.set(path, performance.now());
      if (statusCode >= 400) recordHttpFailure(requestPhase, path, statusCode);
    });
  });
  const poll = async (label, read, passed) => {
    const deadline = Date.now() + 15000;
    let value;
    do {
      value = await read();
      if (passed(value)) return value;
      await new Promise(resolve => setTimeout(resolve, 120));
    } while (Date.now() < deadline);
    assert.fail(`${label}; saw ${JSON.stringify(value)?.slice(0, 360)}`);
  };

  try {
    test = await session(`${origin}/?plugin=cad&role=editor&example=default`);
    const { page, context } = test;
    deadline = setTimeout(() => { void context.close().catch(() => {}); }, 145000);
    page.setDefaultTimeout(9500);
    context.on("response", response => {
      const path = identity(response.url());
      const status = response.status();
      if (status >= 400) recordHttpFailure(phase, path, status);
    });
    context.on("requestfailed", request => {
      const error = request.failure()?.errorText ?? "request failed";
      const record = { phase, path: identity(request.url()), error };
      if (navigating && error === "net::ERR_ABORTED") results.navigationAborts.push(record);
      else results.network.push(record);
    });
    page.on("pageerror", error => results.runtime.push({ phase, error: error.message }));
    page.on("crash", () => results.runtime.push({ phase, error: "Chrome page crashed" }));
    page.on("console", message => {
      const error = message.text();
      if (message.type() === "error" || /guest-panic|actor-trapped|memory access out of bounds/iu.test(error) ||
          (checkWindowCamera && /a kept window setting was not taken/iu.test(error))) results.runtime.push({ phase, error });
    });

    const world = page.locator("#cad-play-shape");
    const drawing = page.locator(`${shape}[data-instances-json]`);
    const documents = page.locator('[data-semio-browser-documents]:visible').first();
    const catalogue = page.locator('[data-semio-documents][role="dialog"]');
    const action = (name, parent = documents) => parent.locator(`[data-semio-browser-document-action="${name}"]`);
    const saved = () => documents.and(page.locator('[data-semio-browser-documents="saved"]')).waitFor({ timeout: 17500 });
    const snapshot = () => page.evaluate(selector => {
      const { dataset } = document.querySelector(selector) ?? {};
      if (!dataset?.instancesJson) return [];
      const meshes = new Map(JSON.parse(dataset.meshesJson ?? "[]").map(mesh => [mesh.id, mesh.content]));
      return JSON.parse(dataset.instancesJson).map(({ id, position, rotation, scale, label, color, disabled, meshId }) => ({
        id, position, rotation, scale, label, color, disabled, geometry: meshes.get(meshId) ?? null,
      })).sort((a, b) => a.id.localeCompare(b.id));
    }, shape);
    const ready = async () => {
      await drawing.waitFor({ timeout: 50000 });
      return poll("Shape shows its document", snapshot, objects => objects.length > 0);
    };
    const showList = async () => {
      if (await catalogue.isVisible()) return catalogue;
      const toggle = action("list");
      if (await toggle.getAttribute("aria-expanded") !== "true") await toggle.click();
      await toggle.and(page.locator('[aria-expanded="true"]')).or(catalogue).first().waitFor();
      return await catalogue.isVisible() ? catalogue : documents;
    };
    const activeDocumentId = async () => {
      const id = await poll("The saved document is active", async () => {
        await showList();
        return page.evaluate(() => {
          const modal = document.querySelector('[data-semio-documents] [data-document-open][aria-current="true"]');
          const inline = document.querySelector('[data-semio-browser-documents] [data-semio-browser-document][aria-current="true"]');
          if (modal?.getClientRects().length) return modal.getAttribute("data-document-open");
          return inline?.getClientRects().length ? inline.getAttribute("data-semio-browser-document") : null;
        });
      }, value => Boolean(value));
      if (await catalogue.isVisible()) {
        await catalogue.getByRole("button", {name: "Close", exact: true}).click();
        await catalogue.waitFor({state: "hidden"});
      }
      return id;
    };
    const navigate = async click => {
      navigating = true;
      try {
        const committed = page.waitForEvent("framenavigated", { predicate: frame => frame === page.mainFrame(), timeout: 16000 });
        await Promise.all([committed, click()]);
        await page.waitForLoadState("domcontentloaded", { timeout: 20000 });
        await ready();
      } finally { navigating = false; }
    };
    const pick = async candidates => {
      const point = await drawing.evaluate((node, positions) => {
        const rect = node.getBoundingClientRect();
        for (const [horizontal, vertical] of positions) {
          const x = Math.round(rect.left + rect.width * horizontal), y = Math.round(rect.top + rect.height * vertical);
          const hit = document.elementFromPoint(x, y);
          if (hit && node.contains(hit)) return [x, y];
        }
        return null;
      }, candidates);
      assert.ok(point, "No candidate point hits the CAD drawing surface");
      await page.mouse.raw.move(...point);
      await page.mouse.raw.click(...point);
      return point;
    };

    const openedAt = performance.now();
    const arrival = await page.goto(test.url, { waitUntil: "domcontentloaded", timeout: 30000 });
    assert.equal(arrival?.status(), 200);
    assert.match(await page.title(), /\bCAD\b/u);
    await ready();
    await poll("Boot entry and CAD core parts were fetched", () => Array.from(required).filter(path => !seen.has(path)), missing => missing.length === 0);
    let prior;
    const seed = await poll("Shape shows a stable starter scene", snapshot, objects => {
      const current = JSON.stringify(objects);
      const stable = objects.length > 0 && current === prior;
      prior = current;
      return stable;
    });
    const elapsed = timestamp => Math.round(timestamp - openedAt);
    const firstPaint = await page.evaluate(() => performance.getEntriesByName("first-contentful-paint")[0]?.startTime ?? null);
    results.phases.push({ phase, seedObjects: seed.length, requiredAssets: required.size,
      compressedCoreBytes: core.parts.reduce((sum, part) => sum + part.bytes, 0),
      coreNetworkCompleteMs: elapsed(Math.max(...partPaths.map(path => seen.get(path)))),
      entryNetworkCompleteMs: elapsed(Math.max(...entryPaths.map(path => seen.get(path)))),
      stableSceneMs: elapsed(performance.now()), firstContentfulPaintMs: firstPaint === null ? null : Math.round(firstPaint) });

    const drawLine = async (before, startPositions, endPositions) => {
      await test.interaction("Line");
      const step = world.locator('[data-slot="window-tool-step-text"]');
      await poll("Line start prompt", () => step.textContent({ timeout: 2000 }).catch(() => ""), value => /start point/iu.test(value));
      const start = await pick(startPositions);
      await poll("Line end prompt", () => step.textContent({ timeout: 2000 }).catch(() => ""), value => /end point/iu.test(value));
      const end = await pick(endPositions);
      const initialIds = new Set(before.map(object => object.id));
      const committed = await poll("One new Line with geometry", snapshot, objects => objects.length === before.length + 1 && objects.some(object => !initialIds.has(object.id) && object.geometry !== null));
      const line = committed.find(object => !initialIds.has(object.id));
      assert.deepEqual(committed.filter(object => initialIds.has(object.id)), before, "The edit changed preexisting objects");
      await page.keyboard.press("Escape");
      await saved();
      return { committed, line, start, end };
    };

    phase = "commit and save a Line";
    const { committed, line, start, end } = await drawLine(seed, [[0.52, 0.65], [0.63, 0.68], [0.45, 0.70]], [[0.71, 0.64], [0.66, 0.51], [0.66, 0.72]]);
    const documentId = await activeDocumentId();
    assert.ok(documentId, "The saved document is not the active list row");
    results.phases.push({ phase, documentId, line, start, end, objectCount: committed.length });

    phase = "open a clean document";
    await action("new").click();
    const emptyNew = process.env.CAD_REQUIRE_EMPTY_NEW === "1";
    const fresh = await poll("New CAD scene", async () => await drawing.isVisible() ? await snapshot() : null,
      objects => objects !== null && (emptyNew ? objects.length === 0 : objects.every(object => object.id !== line.id)));
    const freshId = await activeDocumentId();
    assert.ok(freshId && freshId !== documentId, "New must activate a distinct local document");
    results.phases.push({ phase, documentId: freshId, objectCount: fresh.length });
    phase = "reopen the saved document";
    const list = await showList();
    if (list === catalogue) await catalogue.locator(`[data-document-open=${JSON.stringify(documentId)}]`).click();
    else await action("open", documents.locator(`[data-semio-browser-document=${JSON.stringify(documentId)}]`)).click();
    const waitForExactScene = expected => poll("Saved CAD object IDs and geometry", snapshot, objects => JSON.stringify(objects) === JSON.stringify(expected));
    await waitForExactScene(committed);
    assert.equal(await activeDocumentId(), documentId);
    results.phases.push({ phase, documentId, objectCount: committed.length });

    const offlineEdit = flags.includes("--offline-edit");
    phase = offlineEdit ? "commit a new Line while disconnected" : "commit a new Line in the reopened document";
    if (offlineEdit) {
      await context.setOffline(true);
      assert.equal(await page.evaluate(() => navigator.onLine), false);
    }
    let second;
    try {
      second = await drawLine(committed, [[0.52, 0.66], [0.63, 0.65]], [[0.68, 0.73], [0.63, 0.72]]);
    } finally {
      if (offlineEdit) await context.setOffline(false);
    }
    assert.notEqual(second.line.id, line.id);
    assert.equal(await activeDocumentId(), documentId);
    results.phases.push({ phase, documentId, line: second.line, start: second.start, end: second.end, objectCount: second.committed.length });

    let savedCamera;
    const guestCamera = () => page.evaluate(selector => {
      const value = document.querySelector(selector)?.getAttribute("data-camera-json");
      return value ? JSON.parse(value) : null;
    }, shape);

    if (checkWindowCamera) {
      phase = "save the Shape pane's Top View in the window-config shelf";
      const shelf = () => page.evaluate(async documentId => {
        const name = "semio-window-configs";
        if (!(await indexedDB.databases()).some(database => database.name === name)) return null;
        const database = await new Promise((resolve, reject) => {
          const opening = indexedDB.open(name);
          opening.onupgradeneeded = () => opening.transaction.abort();
          opening.onblocked = () => reject(new Error("Window-config shelf is blocked"));
          opening.onerror = () => reject(opening.error);
          opening.onsuccess = () => resolve(opening.result);
        });
        try {
          const entries = await new Promise((resolve, reject) => {
            const transaction = database.transaction("configs", "readonly");
            const reading = transaction.objectStore("configs").get("document/" + documentId);
            reading.onsuccess = () => resolve(reading.result);
            reading.onerror = () => reject(reading.error);
            transaction.onabort = () => reject(transaction.error);
          });
          const shapes = Array.isArray(entries) ? entries.filter(entry => entry.window_kind_id === "cad-play-shape") : [];
          if (shapes.length !== 1) return null;
          const { window_id: id, envelope_pack: pack } = shapes[0];
          if (typeof id !== "string" || !id || !(pack instanceof Uint8Array) || pack.byteLength === 0 || pack.byteLength > 1048576) return null;
          const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", pack));
          return { id, bytes: pack.byteLength, sha256: Array.from(digest, byte => byte.toString(16).padStart(2, "0")).join("") };
        } finally { database.close(); }
      }, documentId);
      const before = await guestCamera();
      assert.ok(before, "Shape has no guest-published camera");
      const priorPack = await shelf();
      const point = await pick([[0.55, 0.62], [0.65, 0.61], [0.48, 0.68]]);
      await drawing.focus();
      const focus = await drawing.evaluate(host => {
        const pane = host.closest('[data-slot="window"]');
        const focused = document.activeElement === host;
        const hovered = pane?.matches(":hover") ?? false;
        const active = pane?.dataset.active === "true";
        window.cadCameraGateKey = null;
        const record = (event) => {
          if (event.code !== "Digit1") return;
          document.removeEventListener("keydown", record, true);
          window.cadCameraGateKey = {
            code: event.code, trusted: event.isTrusted, handled: null,
            ctrl: event.ctrlKey, meta: event.metaKey, alt: event.altKey, shift: event.shiftKey,
            targetIsShape: event.target === host,
          };
          setTimeout(() => { window.cadCameraGateKey.handled = event.defaultPrevented; }, 0);
        };
        document.addEventListener("keydown", record, true);
        return { focused, hovered, active, pane: pane?.id ?? null };
      });
      results.cameraActivation = { route: "mod+alt+shift+1", point, focus, before };
      assert.deepEqual({ pane: focus.pane, focused: focus.focused, hovered: focus.hovered },
        { pane: "cad-play-shape", focused: true, hovered: true });
      const modifier = process.platform === "darwin" ? "Meta" : "Control";
      results.cameraActivation.chord = `${modifier}+Alt+Shift+Digit1`;
      await page.keyboard.press(results.cameraActivation.chord);
      const cameraKey = () => page.evaluate(() => new Promise(resolve => setTimeout(() => resolve(window.cadCameraGateKey), 0)));
      results.cameraActivation.key = await cameraKey();
      try {
        savedCamera = await poll("Guest camera moved to the Top View", guestCamera, camera =>
          camera?.projection === "orthographic" &&
          Array.isArray(camera.position) && Array.isArray(camera.target) &&
          camera.position[0] === camera.target[0] && camera.position[1] === camera.target[1] &&
          camera.position[2] > camera.target[2] && JSON.stringify(camera) !== JSON.stringify(before));
      } catch (error) {
        results.cameraActivation.key = await cameraKey().catch(() => null);
        results.cameraActivation.viewport = await drawing.getAttribute("data-viewport-camera-json", { timeout: 1000 }).catch(() => null);
        results.cameraActivation.shelf = await shelf().catch(() => null);
        throw error;
      }
      const pack = await poll("Changed Shape WindowConfig reached the shelf", shelf, entry =>
        entry !== null && entry.sha256 !== priorPack?.sha256 && (priorPack === null || entry.id === priorPack.id));
      assert.deepEqual(await waitForExactScene(second.committed), second.committed);
      results.phases.push({ phase, documentId, camera: savedCamera, pack, objectCount: second.committed.length });
    }

    phase = "reload and verify the same saved document";
    await navigate(() => page.reload({ waitUntil: "domcontentloaded", timeout: 20000 }));
    assert.deepEqual(await waitForExactScene(second.committed), second.committed);
    if (checkWindowCamera) {
      phase = "restore the exact guest-published Shape camera";
      const restored = await poll("Reloaded guest Shape camera", guestCamera, camera =>
        JSON.stringify(camera) === JSON.stringify(savedCamera));
      assert.deepEqual(restored, savedCamera);
      results.phases.push({ phase, documentId, camera: restored, objectCount: second.committed.length });
      phase = "reload and verify the same saved document";
    }
    assert.equal(await activeDocumentId(), documentId);
    assert.equal(await test.stopped(), null);
    results.phases.push({ phase, documentId, objectCount: second.committed.length });
    phase = "verify network and actor lifecycle";
    assert.deepEqual({ network: results.network, runtime: results.runtime }, { network: [], runtime: [] }, "Unexpected network or runtime errors");
    results.status = "passed";
  } catch (error) {
    results.status = "failed";
    results.failure = { phase, message: error.message };
    if (test?.page && /document|disconnected/u.test(phase)) {
      results.failure.documentView = await test.page.evaluate(() => {
        const visible = node => node.getClientRects().length > 0;
        const selectors = '[data-semio-browser-documents], [data-semio-browser-document], [role="dialog"], [data-slot*="document"], #cad-play-shape [data-slot="window-engagement-overlay"], #cad-play-shape [data-slot="window-action-pane"]';
        const hosts = [...document.querySelectorAll('#cad-play-shape [data-instances-json]')].filter(visible);
        return {
          scenes: hosts.map(host => JSON.parse(host.getAttribute("data-instances-json") ?? "[]").map(object => object.id)),
          controls: [...document.querySelectorAll(selectors)].filter(visible).slice(0,20).map(node => ({
            attributes: [...node.attributes].filter(attribute => /^(?:data-|aria-|role$|id$)/u.test(attribute.name)).map(attribute => [attribute.name,attribute.value.slice(0,100)]),
            text: node.textContent?.trim().slice(0,220),
          })),
        };
      }).catch(() => undefined);
    }
    process.exitCode = 1;
  } finally {
    clearTimeout(deadline);
    await test?.close();
    await close();
    server.closeAllConnections();
    await new Promise(resolve => server.close(resolve));
    console.log(JSON.stringify(results));
  }
}
