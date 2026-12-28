/** 🔬️ Checks the exact Pages CAD release for all declared extension routes and a trusted selectable model instance. */
import { chromium } from "playwright";
import { anchorDrawing, clickShapeViewport } from "./drawn-points.mjs";

const url = process.argv[2];
if (!url) throw new Error("usage: node cad-extension-runtime-gate.mjs <candidate-url>");
const required = process.env.CAD_REQUIRE_EXTENSIONS === "1";
const requireAutoload = process.env.CAD_REQUIRE_EXTENSION_AUTOLOAD === "1";
const extensions = [
  { pluginId: "cad-extension-aec-building", directory: "🏢️cad-extension-aec-building", moduleId: "aec-building", file: "semio_s_plugin_cad_aec_building_component.js" },
  { pluginId: "cad-extension-aec-building-energy", directory: "🔥️cad-extension-aec-building-energy", moduleId: "aec-building-energy", file: "semio_s_plugin_cad_aec_energy_component.js" },
  { pluginId: "cad-extension-aec-building-structure", directory: "🏟️cad-extension-aec-building-structure", moduleId: "aec-building-structure", file: "semio_s_plugin_cad_aec_structure_component.js" },
  { pluginId: "cad-extension-spatial-shape", directory: "🔷️cad-extension-spatial-shape", moduleId: "spatial-shape", file: "semio_s_plugin_cad_spatial_shape_component.js" },
];
const browser = await chromium.launch({ channel: process.env.CAD_BROWSER_CHANNEL ?? "chrome", headless: true, args: ["--enable-gpu", "--ignore-gpu-blocklist"] });
const page = anchorDrawing(await browser.newPage({ viewport: { width: 1400, height: 900 } }));
const errors = [];
const requests = [];
page.on("request", request => requests.push(new URL(request.url()).pathname));
page.on("pageerror", error => errors.push(error.message));
page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });

try {
  await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  await page.waitForSelector("#cad-play-shape .semio-world-3d-host[data-instances-json]", { timeout: 120000 });
  await page.waitForTimeout(3500);
  const release = await page.evaluate(async () => (await (await fetch("/semio-site.json")).json()).release);
  if (!release) throw new Error("the site does not identify its packed release");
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
      rows.push({ pluginId: ext.pluginId, moduleId: ext.moduleId, descriptorStatus: descriptorResponse.status, moduleStatus: moduleResponse.status, declaredPluginId: pluginId, hasCadComputerContribution: contribution, moduleUrl: prefix + ext.file });
    }
    return rows;
  }, { release, extensions });
  await page.mouse.click(20, 250);
  await page.waitForTimeout(700);
  const point = await clickShapeViewport(page, [350, 220], [[0.35, 0.45], [0.65, 0.45], [0.5, 0.6], [0.4, 0.7]]);
  await page.waitForTimeout(900);
  const selectedIds = await page.evaluate(() => JSON.parse(document.querySelector("#cad-play-shape .semio-world-3d-host")?.getAttribute("data-selection-json") ?? "{}").selectedIds ?? []);
  const autoLoaded = [...new Set(requests.filter(path => path.includes("/🧩️extension-modules/")))];
  const failures = routeChecks.filter(row => row.descriptorStatus !== 200 || row.moduleStatus !== 200 || row.declaredPluginId !== row.pluginId || !row.hasCadComputerContribution);
  if (required && failures.length) throw new Error("missing or malformed CAD extension modules: " + JSON.stringify(failures));
  if (requireAutoload && routeChecks.some(row => !autoLoaded.some(path => decodeURIComponent(path).includes(row.moduleUrl)))) throw new Error("the CAD page did not request every extension module after activation: " + JSON.stringify(autoLoaded));
  if (selectedIds.length === 0) throw new Error("trusted Shape viewport click selected no model object");
  console.log(JSON.stringify({ release, panes: await page.evaluate(() => ["shape", "building", "energy", "structure-classic"].map(name => ({ name, count: JSON.parse(document.querySelector("#cad-play-" + name + " .semio-world-3d-host")?.getAttribute("data-instances-json") ?? "[]").length }))), clickPoint: point, selectedIds, extensionRoutes: routeChecks, browserRequestedExtensionModules: autoLoaded, errors: errors.slice(0, 20) }, null, 2));
} finally { await browser.close(); }
