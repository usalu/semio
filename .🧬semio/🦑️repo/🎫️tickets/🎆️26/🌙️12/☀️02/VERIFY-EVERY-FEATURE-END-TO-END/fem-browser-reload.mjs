import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const [dimension, portOverride] = process.argv.slice(2);
assert.ok(dimension === "2d" || dimension === "3d");
const app = APPS[dimension];
const port = portOverride === undefined ? (dimension === "2d" ? 6248 : 6249) : Number(portOverride);
assert.ok(Number.isInteger(port) && port > 0 && port <= 65535);
const url = `http://127.0.0.1:${port}/?plugin=fem${dimension}&role=editor`;
const out = fileURLToPath(new URL(`./🗑️generated/fem-reload-${dimension}${portOverride === undefined ? "" : "-" + port}/`, import.meta.url));
const browser = await chromium.launch();
const ctx = new Ctx({ ...app, url }, browser, { out, shots: out });

try {
  await ctx.init();
  const bootMs = await ctx.boot();
  const coordinates = async () => {
    assert.ok((await ctx.selectRow(app.rows.node, { group: "Nodes" })).ok);
    const field = await ctx.field("X", ["node.x"]);
    assert.ok(field, "node has an X field");
    return Number(await ctx.readField(field));
  };
  const edit = async value => {
    const changed = await ctx.editField(app.rows.node, "X", { keys: ["node.x"], value, group: "Nodes" });
    assert.ok(changed.pass, changed.observed);
    assert.equal(await coordinates(), value);
    assert.ok(await ctx.solved(150000) >= 0);
  };
  const persistenceSurface = () => ctx.page.evaluate(async () => ({
    pathname: location.pathname,
    origins: [...document.querySelectorAll("[data-surface-session-instance-id]")].map(node => node.getAttribute("data-surface-session-instance-id")),
    localStorageKeys: Object.keys(localStorage),
    sessionStorageKeys: Object.keys(sessionStorage),
    indexedDBNames: (await indexedDB.databases()).map(row => row.name),
  }));

  const original = await coordinates();
  const edited = original + 0.125;
  await edit(edited);
  const counts = await ctx.counts();
  assert.ok(counts?.Nodes > 0);
  const caption = await ctx.caption();
  const before = await persistenceSurface();
  console.log(JSON.stringify({ dimension, phase: "before", bootMs, original, edited, counts, caption, persistence: before }));

  const navigationStart = Date.now();
  const logNavigation = (stage, details = {}) => console.log(JSON.stringify({ dimension, stage, elapsedMs: Date.now() - navigationStart, ...details }));
  const page = ctx.page;
  page.on("request", request => {
    if (request.isNavigationRequest()) logNavigation("navigation-request", { url: request.url() });
  });
  page.on("response", response => {
    if (response.request().isNavigationRequest()) logNavigation("navigation-response", { status: response.status() });
  });
  page.on("requestfailed", request => {
    if (request.isNavigationRequest()) logNavigation("navigation-request-failed", { error: request.failure()?.errorText });
  });
  page.on("framenavigated", frame => {
    if (frame === page.mainFrame()) logNavigation("frame-commit", { url: frame.url() });
  });
  page.on("domcontentloaded", () => logNavigation("domcontentloaded"));
  page.on("pageerror", error => logNavigation("page-error", { message: error.message }));
  page.on("crash", () => logNavigation("page-crash"));
  await page.removeAllListeners("dialog");
  const prompt = () => page.waitForEvent("dialog", { predicate: dialog => dialog.type() === "beforeunload", timeout: 15000 });
  const stayPrompt = prompt();
  const stayNavigation = page.reload({ waitUntil: "commit", timeout: 8000 }).then(() => true, () => false);
  const stay = await stayPrompt;
  logNavigation("beforeunload-dismissed", { type: stay.type() });
  await stay.dismiss();
  assert.equal(await stayNavigation, false, "dismissing the native confirmation prevents a navigation commit");
  assert.equal(await coordinates(), edited, "dismissing reload preserves the edited model");
  assert.equal(await ctx.caption(), caption, "the current solve remains after dismissal");

  const discardPrompt = prompt();
  const reloading = page.reload({ waitUntil: "commit", timeout: 60000 });
  const discard = await discardPrompt;
  logNavigation("beforeunload-accepted", { type: discard.type() });
  await discard.accept();
  await reloading;
  logNavigation("reload-commit-returned");
  const reloadMs = await ctx.until(async () => {
    await ctx.openWorkbench().catch(() => undefined);
    return (await ctx.bootState()).ready;
  }, 180000, 900);
  assert.ok(reloadMs >= 0, "the same page returns to a solved editor after reload");
  const restored = await coordinates();
  const afterCounts = await ctx.counts();
  const afterCaption = await ctx.caption();
  const after = await persistenceSurface();
  console.log(JSON.stringify({ dimension, phase: "after", reloadMs, restored, counts: afterCounts, caption: afterCaption, persistence: after }));
  assert.deepEqual(afterCounts, counts);
  await edit(original + 0.25);
  assert.equal(ctx.consoleSince(0).fatal, 0);
  assert.equal(restored, original, "confirming discard returns to the authored example");
} finally {
  await browser.close();
}
