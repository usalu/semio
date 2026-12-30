/** 🔬️ Checks the exact Pages CAD release for all declared extension routes and a trusted selectable model instance. */
import { chromium } from "playwright";
import { anchorDrawing, clickShapeViewport } from "./drawn-points.mjs";
import { cadExtensionActivationRoutes, proveCadExtensionFactory, reportCadExtensionRuntime } from "./cad-extension-runtime-evidence.mjs";
import components from "./cad-release-components.json" with { type: "json" };

const url = process.argv[2];
if (!url) throw new Error("usage: node cad-extension-runtime-gate.mjs <candidate-url>");
const required = process.env.CAD_REQUIRE_EXTENSIONS === "1";
const requireAutoload = process.env.CAD_REQUIRE_EXTENSION_AUTOLOAD === "1";
const extensions = Object.entries(components).flatMap(([pluginId, component]) => component.extends ? [{
  pluginId,
  directory: component.directory,
  moduleId: pluginId.slice("cad-extension-".length),
  file: component.package.replaceAll("-", "_") + ".js",
}] : []);
const browser = await chromium.launch({ channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined), headless: true, args: ["--enable-gpu", "--ignore-gpu-blocklist"] });
const page = anchorDrawing(await browser.newPage({ viewport: { width: 1400, height: 900 } }));
const errors = [];
const responses = [];
let report;
page.on("response", response => responses.push({ method: response.request().method(), url: response.url(), status: response.status() }));
page.on("pageerror", error => errors.push(error.message));
page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });

try {
  await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  await page.waitForSelector("#cad-play-shape .semio-world-3d-host[data-instances-json]", { timeout: 120000 });
  await page.waitForTimeout(3500);
  const release = await page.evaluate(async () => (await (await fetch("/semio-site.json")).json()).release);
  if (!release) throw new Error("the site does not identify its packed release");
  if (process.env.CAD_EXPECTED_RELEASE && release !== process.env.CAD_EXPECTED_RELEASE) throw new Error("the site serves a different release: " + release);
  await page.mouse.click(20, 250);
  await page.waitForTimeout(700);
  const point = await clickShapeViewport(page, [350, 220], [[0.35, 0.45], [0.65, 0.45], [0.5, 0.6], [0.4, 0.7]]);
  await page.waitForTimeout(900);
  const selectedIds = await page.evaluate(() => JSON.parse(document.querySelector("#cad-play-shape .semio-world-3d-host")?.getAttribute("data-selection-json") ?? "{}").selectedIds ?? []);
  const expectedOrigin = new URL(url).origin;
  const outstanding = () => extensions.filter(extension => !cadExtensionActivationRoutes(responses, expectedOrigin, release, extension).some(path => path.endsWith("/🔣️.json")));
  if (requireAutoload) {
    const deadline = Date.now() + 30000;
    while (outstanding().length && Date.now() < deadline) await page.waitForTimeout(100);
  }
  const autoloadMissing = outstanding();
  const autoLoaded = extensions.flatMap(extension => cadExtensionActivationRoutes(responses, expectedOrigin, release, extension));
  const routeChecks = await page.evaluate(async ({ release, extensions }) => {
    const base = `/r/${release}/🧩️extension-modules/`;
    const rows = [];
    const nested = (value, visit) => {
      if (!value || typeof value !== "object") return;
      visit(value);
      for (const child of Array.isArray(value) ? value : Object.values(value)) nested(child, visit);
    };
    for (const ext of extensions) {
      const prefix = base + ext.directory + "/";
      const descriptorResponse = await fetch(prefix + "🔣️.json");
      const moduleResponse = await fetch(prefix + ext.file);
      let descriptor = null;
      if (descriptorResponse.ok) descriptor = await descriptorResponse.json();
      const manifest = descriptor?.manifest ?? descriptor;
      const pluginId = manifest?.pluginId ?? descriptor?.pluginId ?? null;
      let contribution = false;
      nested(manifest, value => {
        if (value.topic === "cad.computer" && value.payload?.moduleId === ext.moduleId) contribution = true;
      });
      rows.push({ pluginId: ext.pluginId, moduleId: ext.moduleId, descriptorStatus: descriptorResponse.status, moduleStatus: moduleResponse.status, declaredPluginId: pluginId, hasCadComputerContribution: contribution, channel: descriptor?.executionProtocol?.appChannelVersion, moduleUrl: prefix + ext.file });
    }
    return rows;
  }, { release, extensions });
  const failures = routeChecks.filter(row => row.descriptorStatus !== 200 || row.moduleStatus !== 200 || row.declaredPluginId !== row.pluginId || !row.hasCadComputerContribution);
  if (required && failures.length) throw new Error("missing or malformed CAD extension modules: " + JSON.stringify(failures));
  if (requireAutoload && autoloadMissing.length) throw new Error("CAD did not load each extension during normal activation: " + JSON.stringify({ missing: autoloadMissing.map(row => row.pluginId), autoLoaded }));
  if (selectedIds.length === 0) throw new Error("trusted Shape viewport click selected no model object");
  const nativeFactories = [];
  for (const { pluginId, moduleUrl, channel } of routeChecks.filter(row => !failures.includes(row))) {
    let timer;
    try {
      const probe = page.evaluate(proveCadExtensionFactory, { moduleUrl: new URL(moduleUrl, expectedOrigin).href, channel });
      const timeout = new Promise((_, reject) => {
        timer = setTimeout(() => reject(Error("Native browser descriptor probe timed out: " + pluginId)), 90000);
      });
      nativeFactories.push({ pluginId, ...await Promise.race([probe, timeout]) });
    } finally { clearTimeout(timer); }
  }
  const panes = await page.evaluate(() => ["shape", "building", "energy", "structure-classic"].map(name => ({
    name, count: JSON.parse(document.querySelector("#cad-play-" + name + " .semio-world-3d-host")?.getAttribute("data-instances-json") ?? "[]").length,
  })));
  report = { release, panes, clickPoint: point, selectedIds, extensionRoutes: routeChecks, nativeFactories, browserRequestedExtensionModules: autoLoaded };
} finally {
  try {
    await browser.close();
  } finally {
    if (!report && errors.length) reportCadExtensionRuntime({}, errors, false);
  }
}
reportCadExtensionRuntime(report, errors, required || requireAutoload);
