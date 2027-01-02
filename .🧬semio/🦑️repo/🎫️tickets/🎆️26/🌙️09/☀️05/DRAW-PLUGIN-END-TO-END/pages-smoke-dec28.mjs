import { summarizeStartupResources } from "./draw-pages-startup-metrics-dec30.mjs";
import { assertDrawKeyboardPlacement } from "./pages-draw-keyboard-placement-dec30.mjs";
import { assertDrawWheelRoundtripV1 } from "./pages-draw-wheel-dec30.mjs";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { chromium, firefox, webkit } from "playwright";
import { holdDrawUpdate } from "./pages-upgrade-guard-dec29.mjs";
import { assertDrawCacheRecoveryV1, drawCacheKeysV1 } from "./pages-cache-recovery-dec30.mjs";
import { navigatePagesReleaseV1, observePagesUpgradeV1, preflightPagesPinV1, reloadPagesReleaseV1 } from "./pages-smoke-pin-dec30.mjs";
import { openCommandForm } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🎛️commands.mjs";
import { assertPdfPainting } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔮️oracle.mjs";

const argv = process.argv.slice(2);
const pins = argv.reduce((out, arg, index) => arg === "--release-version" ? [...out, index] : out, []);
assert(pins.length <= 1, "Only one --release-version is allowed");
let releaseVersion;
if (pins.length) {
  const index = pins[0];
  releaseVersion = argv[index + 1];
  assert(/^[a-f0-9]{64}$/u.test(releaseVersion ?? ""), "--release-version requires a lowercase SHA-256");
  argv.splice(index, 2);
}
const readDigest = name => {
  const indices = argv.reduce((out, arg, index) => arg === name ? [...out, index] : out, []);
  assert(indices.length <= 1, `Only one ${name} is allowed`);
  if (!indices.length) return undefined;
  const index = indices[0], digest = argv[index + 1];
  assert(/^[a-f0-9]{64}$/u.test(digest ?? ""), `${name} requires a lowercase SHA-256`);
  argv.splice(index, 2);
  return digest;
};
const manifestSha256 = readDigest("--manifest-sha256"), upgradeManifestSha256 = readDigest("--upgrade-manifest-sha256");
const directVite = argv.includes("--vite");
const blankOnly = argv.includes("--blank");
const checkOfflineEviction = argv.includes("--evict-offline-check");
const evictCore = checkOfflineEviction || argv.includes("--evict-core");
const dirtyUpgrade = argv.includes("--dirty-upgrade");
const previewUpgradeBaseline = argv.includes("--preview-upgrade-baseline");
const switches = new Set(["--vite", "--blank", "--evict-core", "--evict-offline-check", "--dirty-upgrade", "--preview-upgrade-baseline"]);
const [origin, locale, channel, failureScreenshot, offline, upgrade] = argv.filter(arg => !switches.has(arg));
assert(origin && ["en", "de"].includes(locale));
assert(!directVite || (!offline && !upgrade && !releaseVersion));
assert(!evictCore || offline === "--offline");
assert(!dirtyUpgrade || upgrade);
assert(!previewUpgradeBaseline || dirtyUpgrade && releaseVersion && manifestSha256 && upgradeManifestSha256,
  "--preview-upgrade-baseline requires a dirty upgrade with both manifests pinned");
assert(!manifestSha256 || releaseVersion, "--manifest-sha256 requires --release-version");
assert(!releaseVersion || manifestSha256, "--release-version requires --manifest-sha256 from the trusted candidate");
assert(!upgradeManifestSha256 || upgrade, "--upgrade-manifest-sha256 requires an upgrade");
assert(!releaseVersion || !upgrade || upgradeManifestSha256, "a pinned upgrade requires --upgrade-manifest-sha256 from the trusted candidate");
const fixture = JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔣️.json", import.meta.url), "utf8"));
const releasePin = releaseVersion ? await preflightPagesPinV1(origin, releaseVersion, fetch, { manifestSha256, previewUpgradeBaseline }) : undefined;
if (releasePin) console.log(`[draw-pages] [preflight] release ${releasePin.version} entry ${releasePin.entry}`);
const manifestUrl = new URL("semio-release.json", origin).href;
const browser = await ({
  firefox: () => firefox.launch(),
  webkit: () => webkit.launch(),
}[channel]?.() ?? chromium.launch({
  channel,
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"],
}));

const page = await browser.newPage({ locale, viewport: { width: 1440, height: 900 } });
await page.addInitScript(() => performance.setResourceTimingBufferSize(2048));
page.setDefaultTimeout(12000);
const failures = new Set();
const failedRequests = new Set();
let phase = "launch", expectedOfflineMiss;
try {
  const observations = [];
  const steps = [];
  const note = (name, layers) => {
    steps.push({ name, layers });
    console.log("[draw-pages] " + name + " " + layers);
  };
  page.on("pageerror", error => failures.add(`[${phase}] ${String(error)}`));
  page.on("console", message => {
    const text = message.text();
    if (message.type() === "error" || text.includes("refused: dispatch-failed")) {
      const {url, lineNumber} = message.location();
      if (phase === "foreground-cache-miss" && url === expectedOfflineMiss && text.startsWith("Failed to load resource")) return;
      failures.add(`[${phase}] ${text}${url ? ` (${url}:${lineNumber})` : ""}`);
    }
  });
  page.on("requestfailed", request => failedRequests.add(`[${phase}] ${request.resourceType()} ${request.url()} ${request.failure()?.errorText ?? ""}`));
  page.on("response", response => {
    if (phase === "foreground-cache-miss" && response.url() === expectedOfflineMiss) return;
    if (response.status() >= 400) failures.add(`[${phase}] ${response.status()} ${response.url()}`);
  });

  const reloadDraw = () => releasePin
    ? reloadPagesReleaseV1(page, origin, releasePin, phase)
    : page.reload({ waitUntil: "domcontentloaded", timeout: 90000 }).then(navigation => ({ navigation }));
  let admittedManifest;
  for (const navigation of ["cold", "reload"]) {
    phase = navigation;
    const start = performance.now();
    let response;
    if (releasePin) {
      const boot = navigation === "cold" ? await navigatePagesReleaseV1(page, origin, releasePin, phase) : await reloadDraw();
      response = boot.navigation;
      admittedManifest = boot.manifest;
    } else response = navigation === "cold" ? await page.goto(origin, { waitUntil: "domcontentloaded", timeout: 90000 }) : (await reloadDraw()).navigation;
    assert.equal(response?.status(), 200);
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
    const state = await page.evaluate(() => ({
      ready: document.documentElement.dataset.semioOsReady,
      error: document.documentElement.dataset.semioOsError,
      lang: document.documentElement.lang,
      title: document.title,
    }));
    assert.equal(state.ready, fixture.ready, JSON.stringify(state));
    assert.equal(state.error, undefined, JSON.stringify(state));
    assert.equal(state.lang, locale);
    await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 30000 });
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    const elapsedMs = Math.round(performance.now() - start);
    const resources = await page.evaluate(() => performance.getEntriesByType("resource").map(
      ({ name, transferSize, encodedBodySize, decodedBodySize }) => ({ name, transferSize, encodedBodySize, decodedBodySize }),
    ));
    const startup = summarizeStartupResources(resources, new URL(origin).origin);
    observations.push({ navigation, elapsedMs, startup, ...state });
  }

  const release = directVite ? { version: null }
    : admittedManifest ?? await page.evaluate(async () => (await fetch("semio-release.json")).json());
  if (!directVite) assert.equal(typeof release.version, "string");
  if (releasePin) assert.equal(release.version, releasePin.version, `[edit] release manifest ${manifestUrl}: version changed`);
  phase = "edit";
  const picker = page.locator('[id="playground.navbar.fixture"]');
  const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const engagement = page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
  const waitLayers = async predicate => {
    const match = locale === "de" ? /(\d+) Ebenen?/ : /(\d+) layers?/;
    let current = Number.NaN;
    for (let attempt = 0; attempt < 75; attempt++) {
      if (!(await status.isVisible())) await engagement.click();
      const [text] = await status.allTextContents();
      current = Number(text?.match(match)?.[1]);
      if (predicate(current)) return current;
      await new Promise(resolve => setTimeout(resolve, 200));
    }
    assert.fail("Unexpected Draw layer count: " + current);
  };
  note("blank", await waitLayers(count => count === 0));
  if (releasePin && !previewUpgradeBaseline) {
    await assertDrawKeyboardPlacement(page, locale === "de" ? "Space" : "Enter");
    note("keyboard-text", await waitLayers(count => count === 1));
    await page.locator('[data-surface-role="editor"] [data-drawing-surface]:visible').first().focus();
    await page.keyboard.press("ControlOrMeta+z");
    await waitLayers(count => count === 0);
  }
  if (releasePin && !previewUpgradeBaseline) {
    phase = "raster-orientation";
    const { assertDrawRasterOrientationV1 } = await import("../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/📥️raster-orientation.mjs");
    const measured = await assertDrawRasterOrientationV1(page, {
      exportCommand: fixture.exportCommand, locale, waitForImport: () => waitLayers(count => count === 1),
      waitForRestore: () => waitLayers(count => count === 0),
      ...(process.env.SEMIO_DRAW_WEBP_ACCEPTANCE === "1" ? { format: "webp", reload: reloadDraw } : {}),
      output: failureScreenshot ? join(dirname(failureScreenshot), `orientation-${channel}.png`) : undefined,
    });
    steps.push({ name: "raster-orientation", ...measured });
    phase = "edit";
  }
  let initialLayers = 0;
  if (!blankOnly) {
    await picker.click();
    await page.getByRole("option", { name: fixture.example.label, exact: true }).click({ timeout: 10000 });
    initialLayers = await waitLayers(count => count > 0);
    note("demo", initialLayers);
  }
  await engagement.click();

  const surface = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first();
  const rectangle = page.locator('[id="shapeRect"]');
  const drawRectangle = async (offset = 0) => {
    if (!(await rectangle.isVisible())) {
      await page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first().click();
      if (!(await rectangle.isVisible())) await page.locator('[id^="ui.utilities."][id$=".group.group:Drawing"]').first().click();
    }
    await rectangle.click({ timeout: 10000 });
    const box = await surface.locator("canvas").first().boundingBox();
    assert(box && box.width && box.height);
    const [x0, y0] = fixture.gesture.from;
    const [x1, y1] = fixture.gesture.to;
    await page.mouse.move(box.x + box.width * (x0 + offset), box.y + box.height * y0);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width * (x1 + offset), box.y + box.height * y1, { steps: fixture.gesture.steps });
    await page.mouse.up();
  };
  await drawRectangle();
  note("rectangle", await waitLayers(count => count === initialLayers + 1));
  await surface.focus();
  await page.keyboard.press("ControlOrMeta+z");
  note("undo", await waitLayers(count => count === initialLayers));
  await surface.focus();
  await page.keyboard.press("ControlOrMeta+Shift+z");
  note("redo", await waitLayers(count => count === initialLayers + 1));
  if (releasePin && !previewUpgradeBaseline && channel === "chromium") {
    phase = "wheel-roundtrip";
    const wheel = await assertDrawWheelRoundtripV1(page, surface.locator("canvas").first());
    steps.push({ name: "wheel-roundtrip", ...wheel });
    phase = "edit";
  }

  const form = await openCommandForm(page, fixture.exportCommand);
  await form.arg("format").click();
  await page.getByRole("option", { name: "PDF", exact: true }).click();
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 60000 }), form.execute.click()]);
  const { width, height } = await assertPdfPainting(await readFile(await download.path()), fixture.export.pages);
  steps.push({ name: "pdf", width, height });

  await page.locator('[id="playground.navbar.roles.viewer"]').click();
  const viewer = page.locator('[data-surface-role="viewer"]').filter({ has: page.locator("canvas:visible") }).first();
  await viewer.waitFor({ state: "visible" });
  assert.equal(await rectangle.isVisible(), false);
  await viewer.focus();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("Delete");
  await page.locator('[id="playground.navbar.roles.editor"]').click();
  note("viewer", await waitLayers(count => count === initialLayers + 1));

  await page.getByText(/saved in this browser|in diesem browser gespeichert/i).first().waitFor({ state: "visible" });
  phase = "restore";
  await reloadDraw();
  await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 90000 });
  note("restored", await waitLayers(count => count === initialLayers + 1));

  if (offline === "--offline") {
    await page.waitForFunction(() => document.documentElement.dataset.semioOffline === "ready", undefined, { timeout: 60000 });
    phase = "offline";
    await page.context().setOffline(true);
    await reloadDraw();
    await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 90000 });
    note("offline-restored", await waitLayers(count => count === initialLayers + 1));
  }

  if (evictCore) {
    phase = "cache-eviction";
    if (checkOfflineEviction) {
      await page.waitForFunction(() => document.documentElement.dataset.semioOffline === "ready", undefined, { timeout: 60000 });
    } else await page.context().setOffline(false);
    const candidates = release.files.filter(file => /(?:^|\/)semio_hub_draw_component\.core(?:-[a-f0-9]{16})?\.wasm\.gz\.bin$/u.test(file.path));
    assert.equal(candidates.length, 1, "The package must include one compressed main Draw core");
    const workerUrl = await page.evaluate(() => navigator.serviceWorker.controller.scriptURL);
    const cacheKeys = drawCacheKeysV1(candidates[0], workerUrl);
    const eviction = await page.evaluate(async keys => {
      const storage = await caches.open("semio-content-v2");
      const deletions = await Promise.all(keys.map(key => storage.delete(key)));
      return { deleted: deletions.some(Boolean), missing: !(await Promise.all(keys.map(key => storage.match(key)))).some(Boolean) };
    }, cacheKeys);
    assert.deepEqual(eviction, { deleted: true, missing: true });
    if (checkOfflineEviction) {
      phase = "foreground-cache-miss";
      const navigationEpoch = await page.evaluate(() => performance.timeOrigin);
      const asset = candidates[0].path.split("/").map(encodeURIComponent).join("/");
      expectedOfflineMiss = await page.evaluate(path => new URL(path, navigator.serviceWorker.controller.scriptURL).href, asset);
      const responseAvailable = await page.evaluate(async url => {
        try { return (await fetch(url, { cache: "no-store" })).ok; } catch { return false; }
      }, expectedOfflineMiss);
      assert.equal(responseAvailable, false, "The controlling worker cannot serve an evicted asset while offline");
      await page.waitForFunction(() => document.documentElement.dataset.semioOffline !== "ready", undefined, { timeout: 15000 });
      steps.push({ name: "foreground-cache-miss-invalidated" });
      phase = "cache-reconnect";
      await page.context().setOffline(false);
      const recovered = await assertDrawCacheRecoveryV1(page, cacheKeys, candidates[0], navigationEpoch);
      steps.push({ name: "rehydrated-core-in-place", ...recovered });
    } else {
      await reloadDraw();
      await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 90000 });
      assert.equal(await page.evaluate(async keys => {
        const cache = await caches.open("semio-content-v2");
        return (await Promise.all(keys.map(key => cache.match(key)))).some(Boolean);
      }, cacheKeys), true);
    }
    note("rehydrated-core", await waitLayers(count => count === initialLayers + 1));
    await page.context().setOffline(true);
    await reloadDraw();
    await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 90000 });
    note("offline-after-eviction", await waitLayers(count => count === initialLayers + 1));
  }

  if (upgrade) {
    phase = "upgrade";
    await page.context().setOffline(false);
    const previous = await page.evaluate(async () => (await fetch("semio-release.json")).json());
    assert.notEqual(previous.version, upgrade);
    assert.equal((await page.request.post(new URL("__draw_test_upgrade", origin).href)).status(), 204);
    const upgradePin = await preflightPagesPinV1(origin, upgrade, fetch, { manifestSha256: upgradeManifestSha256 });
    await page.evaluate(async () => {
      const registration = await navigator.serviceWorker.getRegistration();
      await registration.update();
    });
    const offer = page.getByRole("region").filter({ hasText: /a new version is ready|eine neue version ist bereit/i });
    const reload = offer.getByRole("button", { name: /reload to update|zum aktualisieren neu laden/i });
    await reload.waitFor({ timeout: 120000 });
    let updatedLayers = initialLayers + 1;
    const finishUpgrade = action => observePagesUpgradeV1(page, origin, upgradePin, action);
    if (dirtyUpgrade) {
      const storage = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧬️schema/🔣️.json", import.meta.url), "utf8")).definitions;
      const policy = storage.Policy.const;
      await page.getByText(storage.Messages.const.saved[locale], { exact: true }).first().waitFor({ state: "visible" });
      const originalDocument = await page.evaluate(() => performance.timeOrigin);
      const gate = await holdDrawUpdate(page, { name: policy.name, format: policy.format });
      try {
        await reload.click();
        await gate.waitForPreparation(1);
        await gate.reply(false);
        const refusal = page.getByRole("region").filter({ hasText: /another tab could not save|a drawing still needs to be saved|ein anderer Tab konnte noch nicht speichern|eine zeichnung muss noch gespeichert werden/i });
        const retry = refusal.getByRole("button", { name: /reload to update|zum aktualisieren neu laden/i });
        await retry.waitFor();
        assert.equal(await page.evaluate(() => performance.timeOrigin), originalDocument, "Draw reloaded after a tab refused to update");
        assert.equal(await page.evaluate(async () => (await (await fetch("semio-release.json")).json()).version), previous.version);
        note("upgrade-refused", await waitLayers(count => count === updatedLayers));
        await retry.click();
        await gate.waitForPreparation(2);
        await gate.holdStorage();
        await drawRectangle(0.06);
        ++updatedLayers;
        const saving = page.getByText(storage.Messages.const.saving[locale], { exact: true }).first();
        await saving.waitFor({ state: "visible" });
        note("late-edit", await waitLayers(count => count === updatedLayers));
        let navigationStarted = false;
        const observedNavigation = request => {
          if (request.isNavigationRequest() && request.frame() === page.mainFrame()) navigationStarted = true;
        };
        page.on("request", observedNavigation);
        try {
          await gate.reply(true);
          await gate.waitForReloadPreparation(3);
          await new Promise(resolve => setTimeout(resolve, 350));
          assert.equal(navigationStarted, false, "Draw began reloading while the late save was held");
          assert.equal(await saving.isVisible(), true);
          await finishUpgrade(() => gate.releaseStorage());
        } finally {
          page.off("request", observedNavigation);
        }
      } finally {
        await gate.close();
      }
    } else {
      await finishUpgrade(() => reload.click());
    }
    await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 90000 });
    const current = await page.evaluate(async () => (await fetch("semio-release.json")).json());
    assert.equal(current.version, upgrade);
    note("updated", await waitLayers(count => count === updatedLayers));
  }

  console.log(JSON.stringify({ origin, locale, browser: browser.version(), releaseVersion: release.version, observations, steps, failures: [...failures], failedRequests: [...failedRequests] }, null, 2));
  assert.equal(failures.size, 0, [...failures].join("\n"));
} catch (error) {
  if (failures.size) console.error([...failures].join("\n"));
  if (failedRequests.size) console.error([...failedRequests].join("\n"));
  if (failureScreenshot) await page.screenshot({ path: failureScreenshot, timeout: 5000 }).catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
