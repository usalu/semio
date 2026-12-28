/** 🔁️ Repeats the faults that were found by using the map and the terrain. Usage: node faults.mjs <origin> [screenshot folder] */
import { readFileSync } from "node:fs";
import { launchBrowser } from "./browser.mjs";
const [origin, shots] = process.argv.slice(2);
let failed = 0;
const check = (name, passed, seen = "") => { console.log(passed ? "ok  " : "FAIL", name, passed ? "" : JSON.stringify(seen)?.slice(0, 500)); if (!passed) failed++; };
const { context, close } = await launchBrowser();
const page = await context.newPage();
page.setDefaultTimeout(10000);
page.on("crash", () => check("the page lives", false));
const text = () => page.evaluate(() => document.body.innerText);
const status = () => page.evaluate(() => [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent.trim()).filter(Boolean).join(" | "));
const until = async (test, limit = 12000) => { let seen = ""; for (const end = Date.now() + limit; Date.now() < end; await page.waitForTimeout(100)) if (test(seen = `${await status()} ## ${await text()}`)) return [true, seen]; return [false, seen]; };
const ready = async () => { await page.waitForFunction(() => document.querySelector("canvas") && !document.querySelector("[data-editor-cover]"), null, { timeout: 60000 }); await page.waitForTimeout(3000); };
const drop = (name, body) => page.evaluate(([file, content]) => {
  const data = new DataTransfer(), canvas = [...document.querySelectorAll("canvas")].sort((a, b) => b.clientWidth - a.clientWidth)[0];
  data.items.add(new File([typeof content === "string" ? content : new Uint8Array(content)], file));
  for (const type of ["dragenter", "dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, composed: true, dataTransfer: data, clientX: 640, clientY: 400 }));
}, [name, body]);
const commandOpen = () => page.getByRole("tab", { name: "Transfer" }).isVisible().catch(() => false);
const toggle = async (open) => { if (await commandOpen() !== open) await page.getByRole("button", { name: "Command" }).first().click(); await page.waitForTimeout(500); };
const command = async (tab, name) => { await toggle(true); const choice = page.getByRole("tab", { name: tab }); if (await choice.getAttribute("aria-selected") !== "true") await choice.click(); await page.waitForTimeout(500); if (name) { await page.getByRole("button", { name }).first().click(); await page.waitForTimeout(700); } };
const execute = () => page.getByRole("button", { name: "Execute" }).last().click();
const saveAs = async (format) => {
  await command("Transfer");
  const choice = page.locator('[id$="File.arg.format.input"]').last();
  if (!(await choice.isVisible().catch(() => false))) { await page.getByRole("button", { name: /Export (Map|Terrain) File/ }).first().click(); await page.waitForTimeout(700); }
  await choice.click();
  await page.getByRole("option", { name: format, exact: true }).click();
  const [file] = await Promise.all([page.waitForEvent("download", { timeout: 20000 }), execute()]);
  await toggle(false);
  return readFileSync(await file.path());
};
const square = (x, y, size) => [[x, y], [x + size, y], [x + size, y + size], [x, y + size], [x, y]];
const step = async (name, run) => { try { await run(); } catch (error) { check(name, false, String(error)); if (shots) await page.screenshot({ path: `${shots}/fault-${name.replace(/\W+/g, "-")}.jpg`, type: "jpeg", quality: 60 }); } };
await page.goto(`${origin}/map/`);
await ready();
await page.keyboard.press("Meta+a"); await page.waitForTimeout(800); await page.keyboard.press("Delete"); await page.waitForTimeout(1500);
await step("semicolon csv", async () => {
  await drop("semi.csv", "name;lat;lon\nÖlten;47,35;7,9\nAarau;47,39;8,04\nZug;47,17;8,52\n");
  await page.waitForTimeout(3000); await page.keyboard.press("Meta+a");
  check("a table with semicolons and decimal commas is read", ...(await until((seen) => /\b3 features selected/.test(seen))));
  if (!/MAP VIEW|Total length/.test(await text())) { await page.getByRole("button", { name: /^Inspection/ }).first().click(); await page.waitForTimeout(600); }
  check("the inspection lists the features, not a layer", !/MAP LAYER/.test(await text()) && /SELECTION/.test(await text()), await text());
  await page.getByRole("button", { name: /^Table/ }).first().click();
  await page.waitForTimeout(1200);
  const seen = await text();
  check("names are in dictionary order", seen.lastIndexOf("Aarau") < seen.lastIndexOf("Ölten") && seen.lastIndexOf("Ölten") < seen.lastIndexOf("Zug"), seen.slice(-600));
  await page.getByRole("button", { name: /^Table/ }).first().click();
});
await step("unnamed move", async () => {
  await command("Document", /^Move Feature/);
  await execute();
  check("a command without a feature is refused", ...(await until((seen) => /Name the feature by its id/.test(seen))));
  await toggle(false);
});
await step("holes", async () => {
  await page.keyboard.press("Escape"); await page.keyboard.press("Meta+a"); await page.waitForTimeout(500); await page.keyboard.press("Delete"); await page.waitForTimeout(1200);
  await drop("donut.geojson", JSON.stringify({ type: "FeatureCollection", features: [{ type: "Feature", properties: { name: "Donut", note: "x".repeat(1500) }, geometry: { type: "Polygon", coordinates: [square(8, 47, 0.4), square(8.1, 47.1, 0.15)] } }, { type: "Feature", properties: { name: "nowhere" }, geometry: null }] }));
  check("features without a geometry are told", ...(await until((seen) => /without a geometry that were not imported: 1/.test(seen))));
  await page.waitForTimeout(2000);
  check("a long text shows in the inspection", ...(await until((seen) => /\(1500\)/.test(seen))));
  const wide = await page.evaluate(() => Math.max(0, ...[...document.querySelectorAll("[role=tree]")].filter((tree) => /Total area/.test(tree.textContent)).map((tree) => tree.getBoundingClientRect().width)));
  if (shots) await page.screenshot({ path: `${shots}/fault-wide.jpg`, type: "jpeg", quality: 60 });
  check("and leaves the panel narrow", wide > 0 && wide < 480, wide);
  const svg = (await saveAs("SVG 1.1")).toString();
  check("the SVG keeps the hole", [...svg.matchAll(/ d="([^"]*)"/g)].some(([, path]) => (path.match(/M/gi) ?? []).length === 2), svg.slice(0, 600));
  const geojson = JSON.parse((await saveAs("GeoJSON")).toString());
  check("the GeoJSON holds the file's attributes only", Object.keys(geojson.features[0].properties).sort().join() === "name,note", Object.keys(geojson.features[0].properties));
});
await page.goto(`${origin}/terrain/`);
await ready();
await step("same file twice", async () => {
  const grid = `ncols 20\nnrows 20\nxllcorner 8\nyllcorner 47\ncellsize 0.001\n${Array.from({ length: 20 }, (_, row) => Array.from({ length: 20 }, (_, column) => 400 + row * column).join(" ")).join("\n")}\n`;
  await drop("grid.asc", grid);
  check("a grid is read", ...(await until((seen) => /Saved in this browser/.test(seen))));
  await page.waitForTimeout(3000);
  await drop("grid.asc", grid);
  check("the same file again is no failure", ...(await until((seen) => /already holds its content/.test(seen))));
  await saveAs("PNG Heightmap (16 bit)").then((bytes) => check("the heightmap names its bounds", bytes.includes("Geographic Bounds\0"), bytes.subarray(0, 200).toString("latin1")));
});
await step("grading beside a region", async () => {
  await page.getByRole("button", { name: /^Grade Region/ }).first().click();
  await page.waitForTimeout(700);
  await page.mouse.click(620, 420);
  check("a refused grading says why", ...(await until((seen) => /Click a stored height inside a region/.test(seen.split("##")[0]))));
});
await step("new document", async () => {
  await page.getByRole("button", { name: "New document", exact: true }).last().click();
  await page.waitForTimeout(2500); if (shots) await page.screenshot({ path: `${shots}/fault-new.jpg`, type: "jpeg", quality: 60 });
  check("an empty terrain names the ways to get heights", ...(await until((seen) => /Drop an elevation file here/.test(seen), 20000)));
  await page.getByText(/Saved documents/).first().click();
  await page.waitForTimeout(1200);
  check("documents have readable names", !/s\.gis\.gisterrain@/.test(await text()), await text());
});
await close();
console.log(failed ? `${failed} failed` : "all passed");
process.exit(failed ? 1 : 0);
