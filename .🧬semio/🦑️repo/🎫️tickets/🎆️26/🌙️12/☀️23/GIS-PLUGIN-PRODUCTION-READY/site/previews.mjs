/** 🖼️ Takes the two pictures of the start page from the running site. Usage: node previews.mjs <origin> <output folder> */
import { launchBrowser } from "./tests/browser.mjs";
const [origin, out] = process.argv.slice(2);
const towns = [["Bern", 7.4474, 46.948, 134], ["Thun", 7.6282, 46.758, 44], ["Interlaken", 7.8632, 46.6863, 6], ["Luzern", 8.3093, 47.0502, 82], ["Fribourg", 7.1619, 46.8065, 38], ["Biel", 7.2467, 47.1368, 56], ["Solothurn", 7.5375, 47.2088, 17], ["Burgdorf", 7.6279, 47.059, 17], ["Langnau", 7.7874, 46.9395, 10], ["Spiez", 7.6797, 46.6884, 13], ["Sarnen", 8.2457, 46.8959, 10], ["Olten", 7.9078, 47.3499, 19]];
const feature = (properties, geometry) => ({ type: "Feature", properties, geometry });
const map = { type: "FeatureCollection", features: [
  ...towns.map(([name, lon, lat, inhabitants]) => feature({ name, inhabitants }, { type: "Point", coordinates: [lon, lat] })),
  feature({ name: "Entlebuch" }, { type: "Polygon", coordinates: [[[7.93, 46.86], [8.0, 46.78], [8.1, 46.77], [8.17, 46.86], [8.15, 46.97], [8.08, 47.05], [7.98, 47.0], [7.93, 46.86]], [[8.02, 46.87], [8.09, 46.87], [8.09, 46.93], [8.02, 46.93], [8.02, 46.87]]] }),
  feature({ name: "Aare" }, { type: "LineString", coordinates: [[7.8632, 46.6863], [7.6797, 46.6884], [7.6282, 46.758], [7.56, 46.87], [7.4474, 46.948], [7.27, 47.05], [7.2467, 47.1368], [7.5375, 47.2088], [7.9078, 47.3499]] }),
] };
const { context, close } = await launchBrowser();
const ready = (page) => page.waitForFunction(() => document.querySelector("canvas") !== null && document.body.innerText.includes("Inspection") && !/Loading|Opening/.test([...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent).join(" ")), undefined, { timeout: 60000 });
try {
  const page = await context.newPage();
  await page.goto(`${origin}/map/`);
  await ready(page);
  await page.getByRole("button", { name: "New document" }).click({ timeout: 3000 }).catch(() => {});
  await page.waitForTimeout(1500);
  await page.evaluate((text) => { const data = new DataTransfer(); data.items.add(new File([text], "towns.geojson")); const canvas = [...document.querySelectorAll("canvas")].sort((a, b) => b.clientWidth - a.clientWidth)[0]; for (const type of ["dragenter", "dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, composed: true, dataTransfer: data, clientX: 640, clientY: 400 })); }, JSON.stringify(map));
  await page.waitForTimeout(5000);
  await page.mouse.click(400, 80, { button: "right" });
  await page.getByRole("menuitem", { name: /Colour by Attribute/ }).click();
  await page.getByRole("menuitem", { name: /inhabitants/ }).click();
  await page.waitForTimeout(5000);
  await page.screenshot({ path: `${out}/map.jpg`, quality: 72 });
  await page.goto(`${origin}/terrain/`);
  await ready(page);
  await page.waitForTimeout(1000);
  await page.getByRole("combobox", { name: "Example" }).click();
  await page.getByRole("option", { name: /Alpine/ }).click();
  await page.waitForTimeout(9000);
  await page.screenshot({ path: `${out}/terrain.jpg`, quality: 72 });
} finally { await close(); }
