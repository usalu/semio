/** 🔎️ Inspects focusable map canvases after switching GIS modes. */
import { launchBrowser } from "./browser.mjs";
const [origin] = process.argv.slice(2);
const { context, close } = await launchBrowser();
const page = await context.newPage();
const inspect = async (mode) => {
  const canvases = page.locator("canvas[role=application]");
  const rows = [];
  for (let i = 0; i < await canvases.count(); i++) {
    const canvas = canvases.nth(i);
    const before = await canvas.evaluate((node) => {
      const rect = node.getBoundingClientRect();
      const chain = [];
      for (let current = node; current; current = current.parentElement) if (current.hidden || current.inert || current.getAttribute("aria-hidden") === "true") chain.push({ tag: current.tagName, id: current.id, hidden: current.hidden, inert: current.inert, ariaHidden: current.getAttribute("aria-hidden") });
      return { label: node.getAttribute("aria-label"), tabIndex: node.tabIndex, rect: { x: rect.x, y: rect.y, width: rect.width, height: rect.height }, visibility: getComputedStyle(node).visibility, display: getComputedStyle(node).display, chain };
    });
    const visible = await canvas.isVisible();
    await canvas.focus();
    const after = await canvas.evaluate((node) => ({ focused: document.activeElement === node, active: document.activeElement?.outerHTML.slice(0, 500) }));
    rows.push({ index: i, visible, ...before, ...after });
  }
  console.log(mode, JSON.stringify(rows));
};
try {
  await page.goto(`${origin}/map/`);
  await page.waitForFunction(() => document.querySelector("canvas") !== null && document.body.innerText.includes("Inspection") && !/Loading|Opening|Rebuilding|Drawing/.test([...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent).join(" ")), undefined, { timeout: 60000 });
  await page.waitForTimeout(1500);
  await inspect("editor-before");
  await page.getByRole("button", { name: /^Viewer/ }).click();
  await page.waitForTimeout(6000);
  await inspect("viewer");
  await page.getByRole("button", { name: /^Editor/ }).click();
  await page.waitForTimeout(6000);
  await inspect("editor-after");
} finally { await close(); }
