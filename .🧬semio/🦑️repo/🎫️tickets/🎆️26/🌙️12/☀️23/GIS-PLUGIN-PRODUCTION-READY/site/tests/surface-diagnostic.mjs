/** 🔎️ Observes the map surface without changing the document or focusing a canvas. */
import { launchBrowser } from "./browser.mjs";
const [origin] = process.argv.slice(2);
if (!origin) throw new Error("Origin is required");
const { context, close } = await launchBrowser();
const page = await context.newPage();
const events = [];
page.on("pageerror", (error) => events.push({ type: "pageerror", message: error.message }));
page.on("console", (message) => { if (message.type() === "error") events.push({ type: "console", message: message.text() }); });
const inspect = () => page.evaluate(() => {
  const describe = (node) => {
    const rect = node.getBoundingClientRect(), style = getComputedStyle(node), chain = [];
    for (let item = node; item; item = item.parentElement) if (item.hasAttribute("data-surface-id") || item.hidden || item.inert || item.getAttribute("aria-hidden") === "true" || item.hasAttribute("data-window-focus-boundary")) chain.push({ tag: item.tagName, id: item.id, surface: item.getAttribute("data-surface-id"), controller: item.getAttribute("data-controller-id"), hidden: item.hidden, inert: item.inert, ariaHidden: item.getAttribute("aria-hidden"), focusOwner: item.getAttribute("data-window-focus-owner") });
    return { tag: node.tagName, role: node.getAttribute("role"), label: node.getAttribute("aria-label"), tabIndex: node.tabIndex, rect: { x: rect.x, y: rect.y, width: rect.width, height: rect.height }, display: style.display, visibility: style.visibility, chain };
  };
  return { url: location.href, active: document.activeElement?.outerHTML.slice(0, 500), canvases: [...document.querySelectorAll("canvas")].map(describe), surfaces: [...document.querySelectorAll("[data-surface-id]")].map(describe), status: [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent.trim()).filter(Boolean), dialogs: [...document.querySelectorAll("[role=dialog]")].map(describe), body: document.body.innerText.slice(0, 1500) };
});
try {
  await page.goto(`${origin}/map/`);
  try { await page.waitForFunction(() => document.querySelector("canvas") && document.body.innerText.includes("Inspection"), null, { timeout: 60000 }); } catch (error) { events.push({ type: "ready", message: String(error) }); }
  console.log(JSON.stringify({ snapshot: await inspect(), events }, null, 2));
} finally { await close(); }
