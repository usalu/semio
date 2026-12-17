/** 🔬️ Verifies actual Box Fillet STL and OBJ downloads with independent Three loaders. */
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { Mesh } from "three";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { OBJExporter } from "three/examples/jsm/exporters/OBJExporter.js";
import { STLExporter } from "three/examples/jsm/exporters/STLExporter.js";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import { verifyBoxFilletStlV1 } from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/📤️export/📐️stl.ts";
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

function verify(format: "stl" | "obj", filename: string, content: Uint8Array) {
  if (!filename.toLowerCase().endsWith("." + format)) throw new Error("Download extension does not match the selected format");
  if (format === "stl") return verifyBoxFilletStlV1({ filename, content });
  const decoded = new TextDecoder("utf-8", { fatal: true }).decode(content);
  const scene = new OBJLoader().parse(decoded);
  try {
    const binary = new STLExporter().parse(scene, { binary: true });
    const equivalent = new Uint8Array(binary.buffer, binary.byteOffset, binary.byteLength);
    verifyBoxFilletStlV1({ filename: "converted.stl", content: equivalent });
  } finally {
    scene.traverse(object => { if (object instanceof Mesh) object.geometry.dispose(); });
  }
}

if (process.argv[2] === "--self-test") {
  const geometry = new RoundedBoxGeometry(2, 2, 2, 2, 0.15);
  geometry.translate(1, 1, 1);
  const mesh = new Mesh(geometry);
  const text = new OBJExporter().parse(mesh);
  verify("obj", "fixture.obj", new TextEncoder().encode(text));
  const binary = new STLExporter().parse(mesh, { binary: true });
  verify("stl", "fixture.stl", new Uint8Array(binary.buffer, binary.byteOffset, binary.byteLength));
  let refused = false;
  try { verify("obj", "fixture.obj", new TextEncoder().encode("o empty\n")); } catch { refused = true; }
  geometry.dispose();
  if (!refused) throw new Error("Empty OBJ passed geometry validation");
  console.log(JSON.stringify({ event: "self-test", valid: true, emptyRefused: true }));
} else {
  const format = process.argv[2], language = process.argv[3], origin = process.env.SEMIO_TEST_SERVICE_ORIGIN;
  if ((format !== "stl" && format !== "obj") || (language !== "en" && language !== "de")) throw new Error("Usage: g3d-formats-probe.ts <stl|obj> <en|de>");
  if (!origin || !/^https?:\/\/[^/\s]+$/.test(origin)) throw new Error("SEMIO_TEST_SERVICE_ORIGIN must be the exact served origin");
  const downloadsPath = resolve(import.meta.dir, "🗑️generated", "g3d-format-downloads");
  await mkdir(downloadsPath, { recursive: true });
  const browser = await launchBrowserV1({ downloadsPath });
  try {
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1600, height: 1000 }, locale: language === "en" ? "en-US" : "de-DE" });
    page.on("pageerror", error => console.error("pageerror", error.message));
    page.on("console", message => { const text = message.text(); if (/actor-poll\.terminal|original-turn\.native-return-refused|OwnershipLimit/.test(text)) console.error(text); });
    await page.goto(origin);
    const artifact = page.locator('[id="framework.panel.artifact"]');
    await artifact.waitFor({ timeout: 120000 });
    const skip = page.locator('[id="ui.introduction.skip"]');
    if (await skip.isVisible()) await skip.click();
    const picker = page.locator('[id="playground.navbar.fixture"]');
    const example = language === "en" ? "Box Fillet Preview" : "Kantenrundung Vorschau";
    await picker.click();
    const started = Date.now();
    await page.getByRole("option", { name: example, exact: true }).click();
    await picker.getByText(example, { exact: true }).waitFor({ timeout: 90000 });
    if (await artifact.getAttribute("aria-pressed") !== "true") await artifact.click();
    const evaluated = page.getByRole("treeitem", { name: language === "en" ? /Evaluated/ : /Ausgewertet/ });
    const deadline = Date.now() + 90000;
    while (await evaluated.count() !== 5) {
      if (Date.now() >= deadline) throw new Error(`Expected five evaluated nodes, observed ${await evaluated.count()}`);
      await page.waitForTimeout(100);
    }
    const canvas = page.getByRole("application", { name: language === "en" ? "3D preview canvas" : "3D-Vorschau-Leinwand" });
    const element = await canvas.elementHandle({ timeout: 30000 });
    await page.waitForFunction(element => {
      const host = element?.closest("[data-status-json][data-meshes-json][data-instances-json]");
      if (!host) return false;
      const status = JSON.parse(host.getAttribute("data-status-json")!);
      if (["cancelled", "invalid", "failed", "faulted"].includes(status.phase)) throw new Error("Preview ended in " + status.phase);
      return status.computing !== true && status.progress?.inFlight === 0 && ["complete", "idle"].includes(status.phase) && Object.keys(JSON.parse(host.getAttribute("data-meshes-json")!)).length > 0 && Object.keys(JSON.parse(host.getAttribute("data-instances-json")!)).length > 0;
    }, element, { timeout: 90000, polling: 150 });
    console.log(JSON.stringify({ event: "export-ready", format, language, elapsedMs: Date.now() - started }));
    await canvas.press("ControlOrMeta+Shift+E");
    const field = page.getByRole("combobox", { name: "Format", exact: true }).and(page.locator('[id$=".exportDocument.arg.format.input"]'));
    await field.click();
    await page.getByRole("option", { name: format === "stl" ? (language === "en" ? "STL Mesh" : "STL-Netz") : (language === "en" ? "OBJ Mesh" : "OBJ-Netz"), exact: true }).click();
    const execute = page.getByRole("button").and(page.locator('[id$=".exportDocument-execute"]'));
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 90000 }), execute.click()]);
    const filename = download.suggestedFilename(), file = await download.path();
    if (!file) throw new Error("Export has no local contents");
    const content = new Uint8Array(await Bun.file(file).arrayBuffer());
    verify(format, filename, content);
    console.log(JSON.stringify({ event: "verified-export", format, language, filename, bytes: content.length, elapsedMs: Date.now() - started }));
  } finally { await browser.close(); }
}
