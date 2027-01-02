import assert from "node:assert/strict";
import { mkdirSync, realpathSync, statSync, writeFileSync } from "node:fs";
import { isAbsolute, join, relative, sep } from "node:path";

const [packageRoot, evidenceRun, ...extra] = process.argv.slice(2);
if (packageRoot === "--help" && !evidenceRun) {
  console.log("Usage: selection-guest-trace.mjs SITE EVIDENCE_RUN");
  process.exit(0);
}
assert.ok(packageRoot && !extra.length && /^[a-z0-9][a-z0-9-]{0,40}$/.test(evidenceRun ?? ""), "Supply a mounted package path and a short evidence run name");
const root = realpathSync(packageRoot);
assert.ok(statSync(join(root, "3d", "index.html")).isFile(), "The package must contain the 3D entry point");
const evidence = new URL(`../🗑️generated/${evidenceRun}/`, import.meta.url);
mkdirSync(evidence, { recursive: true });
const { chromium } = await import("playwright");
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  try {
    let path = join(root, decodeURIComponent(new URL(request.url).pathname));
    if (statSync(path).isDirectory()) path = join(path, "index.html");
    const file = realpathSync(path);
    const local = relative(root, file);
    if (!local || local === ".." || local.startsWith(`..${sep}`) || isAbsolute(local) || !statSync(file).isFile()) return new Response("", { status: 404 });
    return new Response(Bun.file(file));
  } catch { return new Response("", { status: 404 }); }
} });
const samples = [], errors = [];
let browser, page;
try {
  browser = await chromium.launch({ channel: "chrome", headless: true });
  page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  await page.addInitScript(() => {
    localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS_HOP_TRACE", "1");
    window.__selectionEvents = [];
    window.__selectionProjection = {};
    let pending;
    const layoutHosts = '[data-window-id="nest3d-layout"] [data-guest-selection-json]';
    const selected = (host, row) => {
      const selection = host.getAttribute("data-guest-selection-json");
      return selection && JSON.parse(selection).selectedIds?.includes(row);
    };
    const observer = new MutationObserver(records => {
      if (!pending) return;
      for (const { target } of records) {
        if (!pending.hosts.has(target) || !selected(target, pending.row)) continue;
        pending.hosts.delete(target);
        pending.projected.push({ surface: target.getAttribute("data-surface-id"), at: performance.now() });
      }
      if (pending.hosts.size) return;
      const { tag, row, dispatchedAt, projected } = pending;
      window.__selectionProjection[tag] = { tag, row, dispatchedAt, projectedAt: projected[0].at, projected };
      pending = undefined;
    });
    observer.observe(document, { attributes: true, attributeFilter: ["data-guest-selection-json"], childList: true, subtree: true });
    const requested = new Map([
      ["click:part:carton-fragile", "click"],
      ["keydown:part:carton-large", "enter"],
    ]);
    for (const type of ["click", "keydown"]) document.addEventListener(type, event => {
      const row = event.target instanceof Element ? event.target.closest("[data-row-id]")?.getAttribute("data-row-id") : null;
      if (!row || !event.isTrusted || (type === "keydown" && event.key !== "Enter")) return;
      const time = performance.now();
      window.__selectionEvents.push({ type, row, key: event.key ?? null, time });
      const tag = requested.get(`${type}:${row}`);
      if (!tag) return;
      const hosts = [...document.querySelectorAll(layoutHosts)].filter(host => host.getClientRects().length);
      if (hosts.length && hosts.every(host => !selected(host, row))) pending = { tag, row, dispatchedAt: time, hosts: new Set(hosts), projected: [] };
    }, true);
  });
  page.setDefaultTimeout(15000);
  page.on("pageerror", error => errors.push(String(error)));
  await page.goto(server.url.origin + "/3d/");
  await page.locator('[data-window-id="nest3d-layout"]').first().waitFor();
  await page.getByRole("button", { name: "Cancel opening", exact: true }).waitFor({ state: "hidden" });
  await page.getByRole("combobox", { name: "Example" }).click();
  await page.getByRole("option", { name: "Mixed Carton Pallet", exact: true }).click();
  await page.getByText("Glassware carton", { exact: true }).first().waitFor();
  await page.getByRole("button", { name: "Cancel opening", exact: true }).waitFor({ state: "hidden" });
  await page.getByRole("button", { name: "Inspection", exact: true }).click();
  const field = name => page.locator(`[data-ui-node-key="nest-nest3d-inspector.${name}.control"]:visible`);
  await field("workLimit").fill("1000000"); await field("workLimit").press("Enter");
  await field("stallRounds").fill("10000"); await field("stallRounds").press("Enter");
  const row = id => page.locator(`[data-row-id="part:${id}"]:visible`).first();
  const sample = async tag => {
    await page.waitForTimeout(1000);
    samples.push({ tag, labels: await field("label").evaluateAll(nodes => nodes.map(node => node.value)), hosts: await page.locator("[data-guest-selection-json]").evaluateAll(nodes => nodes.map(node => ({ visible: !!node.getClientRects().length, selection: node.getAttribute("data-guest-selection-json"), painted: node.getAttribute("data-selection-json") }))), status: await page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]').allTextContents(), rows: await page.locator('[data-row-id^="part:"]:visible').evaluateAll(nodes => nodes.map(node => ({ id: node.getAttribute("data-row-id"), active: node.getAttribute("data-active") }))) });
  };
  await row("carton-large").getByText("Large carton", { exact: true }).click();
  await sample("before-start-click");
  await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  const runStatus = `[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]`;
  const previous = await page.locator(runStatus).evaluateAll(nodes => nodes.map(node => node.getAttribute("data-ui-node-key")));
  await page.getByRole("button", { name: "Start", exact: true }).click();
  const run = await page.waitForFunction(({ previous, runStatus }) => [...document.querySelectorAll(runStatus)].find(node => {
    const key = node.getAttribute("data-ui-node-key");
    return /^framework\.toolRun\.\d+\.status$/.test(key ?? "") && !previous.includes(key) && /^Running\b/.test(node.textContent?.trim() ?? "");
  })?.getAttribute("data-ui-node-key"), { previous, runStatus }).then(result => result.jsonValue());
  await page.getByRole("button", { name: "Inspection", exact: true }).click();
  await sample("running-before-click");
  samples.push({ tag: "click-start", timelineMs: await page.evaluate(() => performance.now()) });
  await row("carton-fragile").getByText("Glassware carton", { exact: true }).click();
  samples.push({ tag: "click-return", timelineMs: await page.evaluate(() => performance.now()) });
  const observeProjection = async (tag, label) => {
    const projection = await page.waitForFunction(tag => window.__selectionProjection[tag], tag, { timeout: 60000 }).then(result => result.jsonValue());
    samples.push({ ...projection, tag: `${tag}-guest-observed`, elapsedMs: projection.projectedAt - projection.dispatchedAt });
    await page.waitForFunction(label => [...document.querySelectorAll('[data-ui-node-key="nest-nest3d-inspector.label.control"]')].some(node => node.getClientRects().length && node.value === label), label, { timeout: 60000 });
  };
  await observeProjection("click", "Glassware carton");
  await sample("after-click-settled");
  await row("carton-large").focus();
  samples.push({ tag: "enter-start", timelineMs: await page.evaluate(() => performance.now()) });
  await page.keyboard.press("Enter");
  samples.push({ tag: "enter-return", timelineMs: await page.evaluate(() => performance.now()) });
  await observeProjection("enter", "Large carton");
  await sample("after-enter-settled");
  await page.getByRole("button", { name: "Tool runs", exact: true }).click();
  const finalStatus = await page.locator(`[data-ui-node-key="${run}"]`).allTextContents();
  samples.push({ tag: "final-run", run, status: finalStatus });
  assert.match(finalStatus[0] ?? "", /^Running\b/, "The measured selection must remain on the same active solve");
} catch (error) {
  errors.push(String(error));
} finally {
  const trace = await page?.evaluate(() => ({
    events: window.__selectionEvents,
    spans: performance.getEntriesByType("measure").filter(entry => entry.name.startsWith("semio.hop."))
      .map(entry => ({ name: entry.name, start: entry.startTime, duration: entry.duration, detail: entry.detail })),
  })).catch(() => undefined) ?? { events: [], spans: [] };
  const trusted = [["click", "click-start", "part:carton-fragile"], ["keydown", "enter-start", "part:carton-large"]];
  for (const [type, startTag, row] of trusted) {
    const started = samples.find(sample => sample.tag === startTag)?.timelineMs;
    const event = trace.events.find(event => event.type === type && event.row === row && event.time >= started);
    const projection = samples.find(sample => sample.tag === startTag.replace("-start", "-guest-observed"));
    if (!event) errors.push(`Trusted ${type} for ${row} was not observed on the measured run`);
    if (!event || !projection || projection.row !== row || projection.dispatchedAt !== event.time || !Number.isFinite(projection.elapsedMs) || projection.elapsedMs < 0) {
      errors.push(`No guest selection projection was observed for the measured ${type} on ${row}`);
    }
  }
  if (!trace.spans.length) errors.push("Guest hop evidence was not observed");
  const result = { source: root, samples, ...trace, errors };
  try {
    writeFileSync(new URL("selection-guest-trace.json", evidence), JSON.stringify(result, null, 2));
    console.log(JSON.stringify({ source: root, samples, events: trace.events, spanCount: trace.spans.length, errors }));
  } finally {
    try { await browser?.close(); } finally { server.stop(); }
  }
  if (errors.length) process.exitCode = 1;
}
