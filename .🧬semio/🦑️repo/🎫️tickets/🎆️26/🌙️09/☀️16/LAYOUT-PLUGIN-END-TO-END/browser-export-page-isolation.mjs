import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";
import { awaitLayoutDownload } from "./layout-download-wait.mjs";
import { validateMedia } from "./media-oracles.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? "export-page-isolation", ["report.json", "page-a.svg", "page-b.svg", "export.png", "failure.png", "downloads", join("downloads", "a".repeat(36))]);
mkdirSync(outDir, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const report = { complete: false, pagePublishedWhileActive: false, errors: [] };
const save = () => writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2));
const id = value => `[id=${JSON.stringify(value)}]`;
const segment = raw => raw.split(/[-_ .]+/).filter(Boolean).map((part, i) => i ? part[0].toUpperCase() + part.slice(1) : part[0].toLowerCase() + part.slice(1)).join("");
let browser, page;
try {
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: join(outDir, "downloads") });
  page = await browser.newPage({ viewport: { width: 1900, height: 1200 }, locale: "en-US", acceptDownloads: true });
  await page.addInitScript(() => {
    window.layoutIsolation = { jobs: {}, pending: {}, sequence: 0, pageEvent: null };
    const WorkerBase = window.Worker;
    window.Worker = class extends WorkerBase {
      constructor(...args) {
        super(...args);
        this.addEventListener("message", ({ data }) => {
          const state = window.layoutIsolation;
          if (data?.kind !== "result") return;
          const call = state.pending[data.requestId];
          if (!call) return;
          delete state.pending[data.requestId];
          const job = state.jobs[call.key];
          if (call.kind === "startJob") job.admitted = data.ok === true;
          if (call.kind === "stepJob") {
            job.steps++;
            job.lastStatus = data.ok ? data.value?.status ?? "unknown" : "error";
            if (["done", "failed", "error"].includes(job.lastStatus)) job.terminal = true;
          }
        });
      }
      postMessage(message, ...options) {
        if (["startJob", "stepJob"].includes(message?.kind)) {
          const state = window.layoutIsolation;
          const key = `${message.actorId}#${String(message.job)}`;
          if (message.kind === "startJob") state.jobs[key] = { actor: message.actorId, job: String(message.job), activation: String(message.activationGeneration), sequence: ++state.sequence, admitted: false, steps: 0, lastStatus: null, terminal: false };
          if (state.jobs[key]) state.pending[message.requestId] = { key, kind: message.kind };
        }
        return super.postMessage(message, ...options);
      }
    };
  });
  page.on("pageerror", error => report.errors.push(error.message));
  page.on("console", message => { if (message.type() === "error" && !message.text().startsWith("[stallprobe] ")) report.errors.push(message.text()); });
  await page.goto(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/?plugin=layout&example=demo", { waitUntil: "domcontentloaded" });
  await page.locator('html[data-semio-os-ready="layout"]').waitFor({ state: "attached", timeout: 180000 });
  const tab = page.locator('[data-slot="mode-dock-tab"][data-window-id="layout-blueprint"][data-active="true"]:visible');
  await tab.waitFor({ timeout: 90000 });
  const owner = await tab.getAttribute("data-window-id");
  assert.equal(owner, "layout-blueprint");
  const trigger = page.locator(`${id(owner + "/page")}[role="combobox"]:visible`);
  if (!await trigger.count()) await page.locator(`${id(`framework.window.${segment(owner)}.measures.unfold`)}:visible`).click();
  await trigger.waitFor();
  const selectPage = async value => {
    await trigger.click();
    const controls = await trigger.getAttribute("aria-controls");
    assert.ok(controls);
    await page.locator(`${id(controls)} [role="option"][data-value=${JSON.stringify(value)}]:visible`).click();
  };
  const waitPage = value => page.waitForFunction(([key, target]) => document.getElementById(key)?.getAttribute("data-published-value") === target, [owner + "/page", value], { timeout: 60000 });
  const command = async (label, verb) => {
    await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    await page.locator('[role="dialog"] [data-slot="command-input"]:visible').fill(label);
    await page.locator(`[role="dialog"] [data-command-item-id=${JSON.stringify(`command.app.layout.s.layout.layout@1/*#editor.${verb}`)}]:visible`).click();
  };
  const reference = async (value, name) => {
    await selectPage(value);
    await waitPage(value);
    const download = await awaitLayoutDownload(page, "exportSvg", () => command("Export Svg", "exportSvg"), 180000);
    assert.equal(await download.failure(), null);
    const path = join(outDir, name);
    await download.saveAs(path);
    const bytes = readFileSync(path);
    await validateMedia("svg", bytes, 2);
    return bytes;
  };
  const a = await reference("page-1", "page-a.svg");
  const b = await reference("page-2", "page-b.svg");
  await selectPage("page-1");
  await waitPage("page-1");
  const sharp = createRequire(import.meta.url)("sharp");
  const decode = bytes => sharp(bytes).removeAlpha().raw().toBuffer({ resolveWithObject: true });
  const [refA, refB] = await Promise.all([decode(a), decode(b)]);
  assert.deepEqual(refA.info, refB.info, "reference pages have comparable geometry");
  const distance = (left, right) => left.reduce((sum, value, index) => sum + Math.abs(value - right[index]), 0) / left.length;
  report.referenceDifference = distance(refA.data, refB.data);
  assert.ok(report.referenceDifference > 0.1, "fixture pages have independently distinguishable pixels");
  await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
  await page.locator('[role="dialog"] [data-slot="command-input"]:visible').fill("Open Tasks");
  await page.locator('[role="dialog"] [data-command-item-id$=".openTaskManager"]:visible').click();
  await page.locator('[data-semio-task-manager-window]:visible').waitFor();
  await selectPage("page-1");
  await waitPage("page-1");
  const before = await page.evaluate(() => window.layoutIsolation.sequence);
  const pendingDownload = page.waitForEvent("download", { timeout: 240000 }).then(download => ({ download }), error => ({ error }));
  await command("Export Png", "exportPng");
  const active = await page.waitForFunction(sequence => {
    const matches = Object.entries(window.layoutIsolation.jobs).filter(([, job]) => job.sequence > sequence && job.admitted && job.steps > 0 && !job.terminal && job.lastStatus === "running");
    return matches.length === 1 ? { key: matches[0][0], ...matches[0][1] } : null;
  }, before, { timeout: 30000 }).then(value => value.jsonValue());
  report.activeJob = active;
  await page.evaluate(({ owner, active }) => {
    const state = window.layoutIsolation;
    const observe = () => {
      const element = document.getElementById(owner + "/page");
      if (element?.getAttribute("data-published-value") !== "page-2" || state.pageEvent) return;
      const job = state.jobs[active.key];
      const row = [...document.querySelectorAll('[data-semio-task-manager-lane="job"]')].find(item => item.getAttribute("data-semio-task-manager-task") === `job:${active.key}`);
      state.pageEvent = { at: performance.now(), active: !!job?.admitted && !job.terminal && job.lastStatus === "running", job: job ? { ...job } : null, row: !!row };
      observer.disconnect();
    };
    const observer = new MutationObserver(observe);
    observer.observe(document.documentElement, { attributes: true, childList: true, subtree: true, attributeFilter: ["data-published-value"] });
    observe();
  }, { owner, active });
  await selectPage("page-2");
  await waitPage("page-2").catch(() => undefined);
  const result = await pendingDownload;
  if (result.error) throw result.error;
  const download = result.download;
  assert.equal(await download.failure(), null);
  const pngPath = join(outDir, "export.png");
  await download.saveAs(pngPath);
  const bytes = readFileSync(pngPath);
  report.media = await validateMedia("png", bytes, 2);
  const png = await decode(bytes);
  assert.deepEqual(png.info, refA.info, "export and reference have comparable geometry");
  report.distanceToA = distance(png.data, refA.data);
  report.distanceToB = distance(png.data, refB.data);
  report.pageEvent = await page.evaluate(() => window.layoutIsolation.pageEvent);
  report.pagePublishedWhileActive = report.pageEvent?.active === true && report.pageEvent?.row === true;
  assert.ok(report.distanceToA < report.distanceToB, "PNG must preserve the page captured at export admission");
  assert.ok(report.pagePublishedWhileActive, "addressed page B must publish while the same export job remains active");
  assert.deepEqual(report.errors, []);
  report.complete = true;
} catch (error) {
  report.failure = String(error?.stack ?? error);
  process.exitCode = 1;
  if (page) await page.screenshot({ path: join(outDir, "failure.png") }).catch(() => {});
} finally {
  save();
  await browser?.close().catch(() => {});
}
