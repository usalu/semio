/** 🧰️ Check committed editor history and the native export through the real browser app. */
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { verifyBoxFilletStl } from "./g3d-stl-oracle.ts";
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const origin = process.env.SEMIO_TEST_SERVICE_ORIGIN;
if (!origin) throw new Error("SEMIO_TEST_SERVICE_ORIGIN is required");
const mode = process.argv[2];
if (mode !== "edit" && mode !== "export") throw new Error("Expected edit or export");
const downloadsPath = resolve(import.meta.dir, "🗑️generated", "g3d-browser-downloads");
if (mode === "export") await mkdir(downloadsPath, { recursive: true });
const browser = await launchBrowserV1(mode === "export" ? { downloadsPath } : {});
try {
  const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1600, height: 1000 }, locale: "en" });
  page.on("pageerror", error => console.error("pageerror", error.message));
  page.on("console", message => {
    const text = message.text();
    if (/actor-poll\.terminal|original-turn\.native-return-refused|OwnershipLimit/.test(text)) console.error(text);
  });
  await page.goto(origin);
  const artifact = page.locator('[id="framework.panel.artifact"]');
  await artifact.waitFor({ timeout: 120000 });
  await page.waitForTimeout(5000);
  const skip = page.locator('[id="ui.introduction.skip"]');
  if (await skip.isVisible()) await skip.click();

  const picker = page.locator('[id="playground.navbar.fixture"]');
  await picker.click();
  const started = Date.now();
  const example = mode === "edit" ? "Mesh Workbench" : "Box Fillet Preview";
  await page.getByRole("option", { name: example, exact: true }).click();
  await picker.getByText(example, { exact: true }).waitFor({ timeout: 90000 });
  if (await artifact.getAttribute("aria-pressed") !== "true") await artifact.click();
  const expected = mode === "edit" ? 7 : 5;
  const evaluated = page.getByRole("treeitem", { name: /Evaluated/ });
  const deadline = Date.now() + 90000;
  while (await evaluated.count() !== expected) {
    if (Date.now() >= deadline) throw new Error(`Expected ${expected} evaluated nodes, observed ${await evaluated.count()}`);
    await page.waitForTimeout(100);
  }
  console.log(JSON.stringify({ event: "evaluated", nodes: expected, elapsedMs: Date.now() - started }));

  if (mode === "edit") {
    await page.getByRole("treeitem", { name: /^Inset\b.*Evaluated/ }).click();
    const inspection = page.locator('[id="framework.panel.inspection"]');
    if (await inspection.getAttribute("aria-pressed") !== "true") await inspection.click();
    const slider = page.getByRole("slider", { name: "Value", exact: true });
    const check = async (value: string) => {
      const deadline = Date.now() + 30000;
      let observed: string | null = null;
      do {
        if (await slider.isVisible()) {
          observed = await slider.evaluate(field => field.getAttribute("aria-valuenow") ?? (field as HTMLInputElement).value, undefined, { timeout: 5000 });
          if (observed === value) {
            console.log(JSON.stringify({ event: "slider", value }));
            return;
          }
        }
        await page.waitForTimeout(100);
      } while (Date.now() < deadline);
      throw new Error(`Expected slider ${value}, observed ${observed}`);
    };
    await check("0.1");
    await slider.press("ArrowRight");
    await check("0.11");
    const history = page.locator('[id="framework.panel.history"]');
    if (await history.getAttribute("aria-pressed") !== "true") await history.click();
    await page.getByRole("button", { name: "Undo", exact: true }).click({ timeout: 30000 });
    await check("0.1");
    await page.getByRole("button", { name: "Redo", exact: true }).click({ timeout: 30000 });
    await check("0.11");
    console.log(JSON.stringify({ event: "history", values: ["0.1", "0.11", "0.1", "0.11"] }));
  } else {
    const canvas = page.getByRole("application", { name: "3D preview canvas" });
    await canvas.waitFor({ timeout: 30000 });
    const target = await canvas.elementHandle();
    const scene = await page.waitForFunction(element => {
      const host = element.closest("[data-status-json][data-meshes-json][data-instances-json]");
      if (!host) return null;
      const status = JSON.parse(host.getAttribute("data-status-json")!);
      const meshes = JSON.parse(host.getAttribute("data-meshes-json")!);
      const instances = JSON.parse(host.getAttribute("data-instances-json")!);
      if (["cancelled", "invalid", "failed", "faulted"].includes(status.phase)) {
        throw new Error("Preview ended in " + status.phase);
      }
      const meshCount = Object.keys(meshes).length;
      const instanceCount = Object.keys(instances).length;
      if (status.computing === true || status.progress?.inFlight !== 0 || !meshCount || !instanceCount) return null;
      if (!["complete", "idle"].includes(status.phase)) return null;
      return { phase: status.phase, meshCount, instanceCount };
    }, target, { timeout: 90000, polling: 150 });
    console.log(JSON.stringify({ event: "export-ready", elapsedMs: Date.now() - started, ...await scene.jsonValue() }));
    await canvas.press("ControlOrMeta+Shift+E");
    const format = page.getByRole("combobox", { name: "Format", exact: true })
      .and(page.locator('[id$=".exportDocument.arg.format.input"]'));
    await format.click();
    await page.getByRole("option", { name: "STL Mesh", exact: true }).click();
    const execute = page.getByRole("button").and(page.locator('[id$=".exportDocument-execute"]'));
    const [download] = await Promise.all([
      page.waitForEvent("download", { timeout: 90000 }),
      execute.click(),
    ]);
    const filename = download.suggestedFilename();
    const path = await download.path();
    if (!path) throw new Error("Export has no local contents");
    const bytes = await Bun.file(path).arrayBuffer();
    const geometry = verifyBoxFilletStl(filename, bytes);
    console.log(JSON.stringify({ event: "export", filename, bytes: bytes.byteLength, ...geometry }));
  }
} finally {
  await browser.close();
}
