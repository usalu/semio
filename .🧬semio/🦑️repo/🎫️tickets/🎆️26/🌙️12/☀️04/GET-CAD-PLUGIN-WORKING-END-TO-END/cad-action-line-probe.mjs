import { chromium } from "playwright";

const pane = process.env.CAD_PROBE_PANE ?? "building";
const command = process.env.CAD_PROBE_COMMAND ?? "PlaceColumn";
const browser = await chromium.launch({ headless: true, args: ["--use-angle=metal"] });
try {
  const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
  page.on("console", message => { if (["error", "warning"].includes(message.type())) console.log(message.type(), message.text().slice(0, 1000)); });
  page.on("pageerror", error => console.log("pageerror", String(error)));
  page.on("response", response => { if (response.status() >= 400) console.log("response", response.status(), response.url().slice(0, 250)); });
  await page.goto("http://127.0.0.1:16320/?plugin=cad&role=editor&example=default", { waitUntil: "domcontentloaded" });
  const surface = page.locator(`[data-surface-id="window:cad-play-${pane}"]`);
  await surface.waitFor({ timeout: 90000 });
  const win = surface.locator('xpath=ancestor::*[@data-slot="window-body"][1]');
  const summarize = async label => console.log(label, JSON.stringify(await win.evaluate(el => ({
    buttons: [...el.querySelectorAll("button")].slice(0, 12).map(node => [node.textContent?.trim(), node.getAttribute("aria-label"), node.getAttribute("title"), node.dataset.slot, node.getAttribute("aria-expanded")]),
    inputs: [...el.querySelectorAll("input")].slice(0, 8).map(node => [node.placeholder,node.value,node.dataset.slot,node.outerHTML.slice(0,150)]),
    hud: el.querySelector('[data-slot="engagement"]')?.innerText.slice(0,300),
    active: document.activeElement?.outerHTML.slice(0,200),
    candidates: [...el.querySelectorAll("[cmdk-item]")].slice(0,6).map(node => node.textContent?.trim()),
    selection: el.querySelector('[data-surface-id]')?.getAttribute("data-selection-json")?.slice(0,500),
    previews: el.querySelector('[data-surface-id]')?.getAttribute("data-engagement-preview-json")?.slice(0,1200),
    meshes: JSON.parse(el.querySelector('[data-surface-id]')?.getAttribute("data-meshes-json") ?? "[]").length,
  }))));
  await summarize("before");
  const actions = win.getByRole("button", { name: /Actions/ }).first();
  await actions.click({ timeout: 5000 });
  await page.waitForTimeout(1000);
  await summarize("clicked-actions");
  await win.locator('[data-slot="window-search-overlay"] button').first().click({ timeout: 5000 });
  await page.waitForTimeout(1000);
  await summarize("clicked-search");
  const entry = win.locator('input[placeholder*="Action"]').first();
  await entry.click({ timeout: 5000 });
  await entry.pressSequentially(command, { delay: 100 });
  await page.waitForTimeout(700);
  await summarize("typed-box");
  await page.keyboard.press("Enter");
  await page.waitForTimeout(1200);
  await summarize("pressed-enter");
  for (const [i, [fx, fy]] of [[0.62, 0.76], [0.82, 0.72], [0.76, 0.84], [0.73, 0.70]].entries()) {
    const rect = await surface.boundingBox();
    if (!rect) throw Error("CAD pane unavailable");
    const x = rect.x + rect.width * fx;
    const y = rect.y + rect.height * fy;
    await page.mouse.move(x, y, { steps: 4 });
    await page.waitForTimeout(500);
    console.log("pick-target", i, await page.evaluate(({ x, y }) => {
      const node = document.elementFromPoint(x, y);
      return node && [node.tagName, node.id, node.className, node.closest("[data-surface-id]")?.getAttribute("data-surface-id")];
    }, { x, y }));
    await summarize(`hover-${i}`);
    await page.mouse.click(x, y, { delay: 80 });
    await page.waitForTimeout(1200);
    await summarize(`pick-${i}`);
    if (await win.getByText("Step: Idle").count() > 0) break;
  }
} finally {
  await browser.close();
}
