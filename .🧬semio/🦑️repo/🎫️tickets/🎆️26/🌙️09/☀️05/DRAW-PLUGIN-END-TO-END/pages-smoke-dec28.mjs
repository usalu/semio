import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium, firefox, webkit } from "playwright";
import { openCommandForm } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🎛️commands.mjs";
import { assertPdfPainting } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔮️oracle.mjs";

const directVite = process.argv.includes("--vite");
const blankOnly = process.argv.includes("--blank");
const [origin, locale, channel, failureScreenshot, offline, upgrade] = process.argv.slice(2).filter(arg => arg !== "--vite" && arg !== "--blank");
assert(origin && ["en", "de"].includes(locale));
assert(!directVite || (!offline && !upgrade));
const fixture = JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔣️.json", import.meta.url), "utf8"));
const browser = await ({
  firefox: () => firefox.launch(),
  webkit: () => webkit.launch(),
}[channel]?.() ?? chromium.launch({
  channel,
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"],
}));

const page = await browser.newPage({ locale, viewport: { width: 1440, height: 900 } });
page.setDefaultTimeout(12000);
const failures = new Set();
const failedRequests = new Set();
let phase = "launch";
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
      failures.add(`[${phase}] ${text}${url ? ` (${url}:${lineNumber})` : ""}`);
    }
  });
  page.on("requestfailed", request => failedRequests.add(`[${phase}] ${request.resourceType()} ${request.url()} ${request.failure()?.errorText ?? ""}`));
  page.on("response", response => {
    if (response.status() >= 400) failures.add(`[${phase}] ${response.status()} ${response.url()}`);
  });

  for (const navigation of ["cold", "reload"]) {
    phase = navigation;
    const start = performance.now();
    const response = await page.goto(origin, { waitUntil: "domcontentloaded", timeout: 90000 });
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
    observations.push({ navigation, elapsedMs: Math.round(performance.now() - start), ...state });
  }

  const release = directVite ? { version: null } : await page.evaluate(async () => (await fetch("semio-release.json")).json());
  if (!directVite) assert.equal(typeof release.version, "string");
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
  if (!(await rectangle.isVisible())) {
    await page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first().click();
    if (!(await rectangle.isVisible())) await page.locator('[id^="ui.utilities."][id$=".group.group:Drawing"]').first().click();
  }
  await rectangle.click({ timeout: 10000 });
  const box = await surface.locator("canvas").first().boundingBox();
  assert(box && box.width && box.height);
  const [x0, y0] = fixture.gesture.from;
  const [x1, y1] = fixture.gesture.to;
  await page.mouse.move(box.x + box.width * x0, box.y + box.height * y0);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width * x1, box.y + box.height * y1, { steps: fixture.gesture.steps });
  await page.mouse.up();
  note("rectangle", await waitLayers(count => count === initialLayers + 1));
  await surface.focus();
  await page.keyboard.press("ControlOrMeta+z");
  note("undo", await waitLayers(count => count === initialLayers));
  await surface.focus();
  await page.keyboard.press("ControlOrMeta+Shift+z");
  note("redo", await waitLayers(count => count === initialLayers + 1));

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
  await page.reload({ waitUntil: "domcontentloaded" });
  await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 90000 });
  note("restored", await waitLayers(count => count === initialLayers + 1));

  if (offline === "--offline") {
    await page.waitForFunction(() => document.documentElement.dataset.semioOffline === "ready", undefined, { timeout: 60000 });
    phase = "offline";
    await page.context().setOffline(true);
    await page.reload({ waitUntil: "domcontentloaded" });
    await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 90000 });
    note("offline-restored", await waitLayers(count => count === initialLayers + 1));
  }

  if (upgrade) {
    phase = "upgrade";
    await page.context().setOffline(false);
    const previous = await page.evaluate(async () => (await fetch("semio-release.json")).json());
    assert.notEqual(previous.version, upgrade);
    assert.equal((await page.request.post(new URL("__draw_test_upgrade", origin).href)).status(), 204);
    await page.evaluate(async () => {
      const registration = await navigator.serviceWorker.getRegistration();
      await registration.update();
    });
    const offer = page.getByRole("region").filter({ hasText: /a new version is ready|eine neue version ist bereit/i });
    const reload = offer.getByRole("button", { name: /reload to update|zum aktualisieren neu laden/i });
    await reload.waitFor({ timeout: 120000 });
    await Promise.all([
      page.waitForEvent("framenavigated", { predicate: frame => frame === page.mainFrame(), timeout: 90000 }),
      reload.click(),
    ]);
    await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 90000 });
    const current = await page.evaluate(async () => (await fetch("semio-release.json")).json());
    assert.equal(current.version, upgrade);
    note("updated", await waitLayers(count => count === initialLayers + 1));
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
