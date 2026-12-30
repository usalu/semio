/** 🚪 Verifies a native IFC door filling in the hosted opening and its reversible deletion. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import plan from "./ifc-door-filling-browser.json";
import windowPlan from "./ifc-window-filling-browser.json";

const withWindow = process.env.IFC_TEST_OPENING_FILLING === "window";
const hasChooser = withWindow || process.env.IFC_TEST_OPENING_FILLING === "door";
const elementName = withWindow ? windowPlan.name : plan.doorName;
const panelThickness = withWindow ? windowPlan.panelThickness : plan.panelThickness;
const kind = withWindow ? "window" : "door";
const prefix = hasChooser ? "#opening-filling" : "#opening-door";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("adds and removes a native " + kind + " filling in a rectangular IFC wall opening", async () => {
  const original = await readFile(new URL("./" + plan.fixture, import.meta.url));
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1200, height: 900 } });
    page.setDefaultTimeout(5000);
    const save = async () => {
      const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await file.path())!);
    };
    const centre = (state: "empty" | "panel") => page.waitForFunction(value => {
      const canvas = document.querySelector<HTMLCanvasElement>("#view");
      const controls = document.querySelector<HTMLElement>("#frame-controls");
      if (!canvas || !controls?.hidden) return false;
      const image = canvas.getContext("2d")?.getImageData(Math.floor(canvas.width / 2) - 5, Math.floor(canvas.height / 2) - 5, 11, 11);
      if (!image) return false;
      let matching = 0;
      for (let index = 3; index < image.data.length; index += 4) {
        const alpha = image.data[index]!;
        if (value.state === "empty" ? alpha === 0 : value.withWindow ? alpha >= 16 && alpha < 230 : alpha > 230) matching++;
      }
      return matching >= 85;
    }, { state, withWindow });
    const rows = (buffer: Buffer) => new Map([...buffer.toString().matchAll(/^#(\d+)=[^\n]+;$/gm)].map(([row, id]) => [id, row]));
    const opening = page.locator("#opening-title"), entity = page.locator("#entity"), form = page.locator(prefix);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: plan.fixture, mimeType: "application/x-ifc", buffer: original });
    await entity.selectOption(plan.opening);
    await page.locator("#view-direction").selectOption("front");
    await centre("empty");
    await opening.getByText("Edit opening", { exact: true }).click();
    await form.getByText("Fill opening with door", { exact: true }).click({ timeout: 3000 });
    if (withWindow) {
      const radio = form.getByRole("radio", { name: "Window", exact: true });
      if (process.env.IFC_RADIO_FILLINGS === "1") {
        await radio.focus();
        await radio.press("Space");
        expect(await radio.isChecked()).toBe(true);
      } else {
        await page.locator(prefix + "-kind").selectOption("window");
      }
    }
    await page.locator(prefix + "-name").fill(elementName);
    const thickness = page.locator(prefix + "-thickness");
    const apply = form.getByRole("button", { name: "Create " + kind, exact: true });
    await thickness.fill("1");
    await apply.click();
    await page.locator("#status").getByText("Use a positive panel thickness no greater than the opening depth.", { exact: false }).waitFor();
    expect(await save()).toEqual(original);
    await thickness.fill(String(panelThickness));
    await apply.click();
    await centre("panel");
    const actual = await save(), text = actual.toString(), current = rows(actual), previous = rows(original);
    const id = text.match(new RegExp("^#([1-9][0-9]*)=IFC" + kind.toUpperCase() + "\\(", "mu"))?.[1];
    expect(id).toBeDefined();
    expect(await entity.inputValue()).toBe(id);
    expect(current.get(plan.host)).toEqual(previous.get(plan.host));
    expect(current.get(plan.opening)).toEqual(previous.get(plan.opening));
    expect(current.get(plan.voidRelation)).toEqual(previous.get(plan.voidRelation));
    expect(current.get(plan.containment)).toContain("(#" + plan.host + ",#" + id + "),#" + plan.storey);
    const relation = text.match(new RegExp("^#([1-9][0-9]*)=IFCRELFILLSELEMENT\\([^\\n]*,#" + plan.opening + ",#([1-9][0-9]*)\\);$", "mu"));
    expect(relation?.[2]).toBe(id);
    await page.locator("#undo").click();
    await centre("empty");
    expect(await save()).toEqual(original);
    await page.locator("#redo").click();
    await centre("panel");
    expect(await save()).toEqual(actual);
    await entity.selectOption(id!);
    await page.locator("#delete-occurrence summary").click();
    await page.locator("#delete-occurrence-apply").click();
    await centre("empty");
    const removed = await save(), remaining = rows(removed);
    expect(remaining.has(id!)).toBe(false);
    expect(remaining.has(relation![1]!)).toBe(false);
    for (const keep of [plan.host, plan.opening, plan.voidRelation, plan.containment]) expect(remaining.get(keep)).toEqual(previous.get(keep));
    await page.locator("#undo").click();
    expect(await save()).toEqual(actual);
    if (process.env.IFC_CAPTURE_DOOR_FILL === "1") {
      await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-" + kind + "-filling-browser.ifc"), actual);
      await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-" + kind + "-filling-deleted-browser.ifc"), removed);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);
