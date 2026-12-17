import assert from "node:assert/strict";
import { chromium } from "playwright";

const pageUrl = new URL(process.argv[2]);
assert(["localhost", "127.0.0.1"].includes(pageUrl.hostname), "expected a local Process3D development URL");
const band = process.argv.includes("--band");
const plunge = process.argv.includes("--plunge");
const routed = band || process.argv.includes("--routed");

const browser = await chromium.launch({ headless: true }).catch((error) => {
  if (!String(error).includes("Executable doesn't exist")) throw error;
  return chromium.launch({ channel: "chrome", headless: true });
});

try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto(pageUrl.toString());
  const workshop = page.getByRole("button", { name: "Workshop", exact: true });
  await workshop.waitFor({ timeout: 30000 });
  await page.getByText("Opening example Demo", {exact:false}).first().waitFor({state:"hidden",timeout:180000});
  await page.getByText("No example",{exact:true}).first().waitFor({state:"hidden",timeout:240000});
  await workshop.click({ timeout: 30000 });
  const routerCapability = routed || plunge ? "Routed Pass" : "Pocket";
  await page.getByText(`CNC Router — ${routerCapability}`, { exact: true }).first().waitFor({ timeout: 30000 });
  for (const machine of ["Circular Saw", "Band Saw", "CNC Router"]) {
    assert(await page.getByText(machine, { exact: true }).first().isVisible(), `the timber workshop contains ${machine}`);
  }
  for (const generic of ["Generic Saw", "Generic Drill", "Generic Attacher"]) {
    assert.equal(await page.getByText(generic, { exact: true }).count(), 0, `the workshop excludes ${generic}`);
  }

  await page.keyboard.press("Escape");
  await page.getByText(`CNC Router — ${routerCapability}`, { exact: true }).first().waitFor({state:"hidden",timeout:10000});

  const workpiece = page.locator("canvas:visible").first();
  const hit = await workpiece.evaluate(canvas => {
    const rect = canvas.getBoundingClientRect();
    const points = [0.5, 0.35, 0.65, 0.25, 0.75].flatMap(x => [0.5, 0.4, 0.6, 0.3, 0.7].map(y => [rect.x + rect.width*x, rect.y + rect.height*y]));
    const tagged = points.map(([x,y]) => {
      const match = document.elementFromPoint(x,y);
      return {x,y,element:match?.tagName,visibleCanvas:!!match && (match===canvas || (match.contains(canvas) && !!match.closest("[data-surface-id=\"window:process-workpiece\"]"))),origin:match?.getAttribute("data-ui-id"),container:match?.parentElement?.getAttribute("data-ui-id")};
    });
    return { canvas: canvas.parentElement?.outerHTML.slice(0,320), tagged, point:tagged.find(row=>row.visibleCanvas) };
  });
  assert(hit.point, JSON.stringify(hit));
  await page.mouse.click(hit.point.x, hit.point.y, {button:"right"});
  const screwGun = page.getByText("Screw Gun", { exact: true }).last();
  await screwGun.hover({ timeout: 10000 });
  await page.getByText("Screw", { exact: true }).last().click({ timeout: 10000 });
  const status = page.getByText("Screw Gun · Screw", { exact: true });
  await status.waitFor({ timeout: 15000 });
  await page.keyboard.press("Escape");
  await status.waitFor({ state: "hidden", timeout: 10000 });

  if (plunge) {
    await page.mouse.click(hit.point.x, hit.point.y, {button:"right"});
    await page.getByText("Circular Saw", {exact:true}).last().hover({timeout:10000});
    await page.getByText("Plunge Groove", {exact:true}).last().click({timeout:10000});
    const pick=page.getByText("Circular Saw · Plunge Groove · Choose the groove start on the timber face",{exact:true});
    await pick.waitFor({timeout:15000});
    await page.keyboard.press("Escape");
    await pick.waitFor({state:"hidden",timeout:10000});
  }

  if (routed) {
    await page.getByRole("button", { name: "Catalogue", exact: true }).click({ timeout: 10000 });
    await page.getByRole("button", { name: "Stock", exact: true }).click({ timeout: 10000 });
    await page.getByRole("button", { name: "Box", exact: true }).click({ timeout: 10000 });
    const router = page.getByRole("button", { name: /CNC Router — Routed Pass/ }).and(page.locator("button:enabled"));
    await router.click({ timeout: 30000 });
    const route = page.getByText("CNC Router · Routed Pass · Pick a start point on the top face", { exact: true });
    await route.waitFor({ timeout: 10000 });
    await page.keyboard.press("Escape");
    await route.waitFor({ state: "hidden", timeout: 10000 });
  }

  if (band) {
    const timber = page.getByRole("button", { name: "Timber Blank", exact: true });
    if (!await timber.isVisible()) await page.getByRole("button", { name: "Stock", exact: true }).click({ timeout: 10000 });
    await timber.click({ timeout: 10000 });
    const contour = page.getByRole("button", { name: /Band Saw — Curve Cut/ }).and(page.locator("button:enabled"));
    await contour.click({ timeout: 30000 });
    const entry = page.getByText("Band Saw · Curve Cut · Choose the entry edge", { exact: true });
    await entry.waitFor({ timeout: 10000 });
    await page.keyboard.press("Escape");
    await entry.waitFor({ state: "hidden", timeout: 10000 });
  }

  assert.deepEqual(errors, []);
  const armed = ["Screw Gun", ...(plunge ? ["Circular Saw"] : []), ...(routed ? ["CNC Router"] : []), ...(band ? ["Band Saw"] : [])];
  console.log(`The browser listed the installed machines, armed ${armed.join(", ")}, and dismissed placement`);
} finally {
  await browser.close();
}
