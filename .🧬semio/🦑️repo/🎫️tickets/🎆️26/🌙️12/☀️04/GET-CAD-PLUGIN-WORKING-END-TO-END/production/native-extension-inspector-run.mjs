/** 🔬️ Checks extension-gated native CAD inspector rows in one exact packed candidate. */
import { chromium } from "playwright";
import { cadExtensionActivationRoutes } from "./cad-extension-runtime-evidence.mjs";

const url = process.argv[2];
if (!url) throw new Error("usage: node native-extension-inspector-run.mjs <candidate-url>");
const extensions = [
  { pluginId: "cad-extension-spatial-shape", moduleId: "spatial-shape", directory: "🔷️cad-extension-spatial-shape" },
  { pluginId: "cad-extension-aec-building-energy", moduleId: "aec-building-energy", directory: "🔥️cad-extension-aec-building-energy" },
  { pluginId: "cad-extension-aec-building-structure", moduleId: "aec-building-structure", directory: "🏟️cad-extension-aec-building-structure" },
];
const rows = [
  "computer.spatial.shape.geometry.objectCount",
  "computer.spatial.shape.geometry.solidCount",
  "computer.spatial.shape.geometry.totalVolume",
  "computer.spatial.shape.geometry.totalSurfaceArea",
  "computer.spatial.shape.geometry.sizeX",
  "computer.spatial.shape.geometry.sizeY",
  "computer.spatial.shape.geometry.sizeZ",
  "computer.energy.demand.heatedVolume",
  "computer.energy.demand.envelopeArea",
  "computer.energy.demand.annualHeatingDemand",
  "computer.energy.demand.specificDemand",
  "computer.structure.stability.elementCount",
  "computer.structure.stability.structuralVolume",
  "computer.structure.stability.estimatedMass",
  "computer.structure.stability.stabilityIndex",
];
const browser = await chromium.launch({ channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined), headless: true, args: ["--enable-gpu", "--ignore-gpu-blocklist"] });
const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
const errors = [];
const responses = [];
page.on("response", response => responses.push({ url: response.url(), method: response.request().method(), status: response.status() }));
page.on("pageerror", error => errors.push(error.message));
page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });

try {
  await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  await page.waitForSelector("#cad-play-shape .semio-world-3d-host[data-instances-json]", { timeout: 120000 });
  const release = await page.evaluate(async () => (await (await fetch("/semio-site.json")).json()).release);
  if (!release) throw new Error("the site does not identify its packed release");
  if (process.env.CAD_EXPECTED_RELEASE && release !== process.env.CAD_EXPECTED_RELEASE) throw new Error("the site serves a different release: " + release);
  const origin = new URL(url).origin;
  const descriptorPath = extension => `/r/${release}/🧩️extension-modules/${extension.directory}/🔣️.json`;
  const loadedRoutes = () => extensions.map(extension => {
    const path = descriptorPath(extension);
    return {pluginId: extension.pluginId, path, loaded: cadExtensionActivationRoutes(responses, origin, release, extension).includes(path)};
  });
  const deadline = Date.now() + 30000;
  let loaded = loadedRoutes();
  while (loaded.some(entry => !entry.loaded) && Date.now() < deadline) {
    await page.waitForTimeout(100);
    loaded = loadedRoutes();
  }
  if (loaded.some(entry => !entry.loaded)) throw new Error("CAD extension descriptors were not fetched successfully: " + JSON.stringify(loaded));
  const descriptors = await page.evaluate(async ({ release, extensions }) => {
    const rows = [];
    for (const extension of extensions) {
      const path = `/r/${release}/🧩️extension-modules/${extension.directory}/🔣️.json`;
      const response = await fetch(path);
      const descriptor = response.ok ? await response.json() : null;
      const manifest = descriptor?.manifest ?? descriptor;
      const contribution = manifest?.topicContributions?.find(row => row.topic === "cad.computer" && row.payload?.appId === "cad-play" && row.payload?.moduleId === extension.moduleId);
      rows.push({ pluginId: extension.pluginId, descriptorStatus: response.status, descriptorPath: path, declaredPluginId: manifest?.pluginId ?? null, moduleId: contribution?.payload?.moduleId ?? null });
    }
    return rows;
  }, { release, extensions });
  if (descriptors.some(row => row.descriptorStatus !== 200 || row.declaredPluginId !== row.pluginId || !row.moduleId)) throw new Error("CAD descriptors do not declare the exact accepted computers: " + JSON.stringify(descriptors));
  const selection = await page.evaluate(() => JSON.parse(document.querySelector("#cad-play-shape .semio-world-3d-host")?.getAttribute("data-selection-json") ?? "{}").selectedIds ?? []);
  if (selection.length) throw new Error("the inspector witness requires the no-selection model summary: " + JSON.stringify(selection));
  const inspectorTab = page.locator("[data-slot=panel-tab-button]").filter({ hasText: /Inspection|Inspektion/ }).first();
  if (await inspectorTab.count()) await inspectorTab.click();
  const rendered = {};
  for (const suffix of rows) {
    const row = page.locator(`[id$="${suffix}"]`).first();
    await row.waitFor({ state: "visible", timeout: 30000 });
    const value = (await row.innerText()).trim();
    if (!/\d/.test(value)) throw new Error(`inspector row ${suffix} has no numeric output: ${value}`);
    rendered[suffix] = value;
  }
  if (errors.length) throw new Error("browser errors: " + JSON.stringify(errors.slice(0, 20)));
  console.log(JSON.stringify({ release, extensionDescriptors: loaded, declaredComputers: descriptors, inspectorRows: rendered, errors }, null, 2));
} finally {
  await browser.close();
}
