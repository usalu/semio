/** 📏️ Imports a map file served by the site, reloads and times both. Usage: node large-import.mjs <origin> <path of the file> [screenshot folder] */
import { launchBrowser } from "../site/tests/browser.mjs";
const [origin, path, shots] = process.argv.slice(2);
const { context, close } = await launchBrowser();
const status = () => [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent.trim()).filter(Boolean).join(" | ");
try {
  const page = await context.newPage(), logs = [];
  page.on("console", (message) => { if (["error", "warning"].includes(message.type())) logs.push(message.text().slice(0, 300)); });
  await page.goto(`${origin}/map/`);
  await page.waitForFunction(() => document.querySelector("canvas") !== null && document.body.innerText.includes("Inspection") && !/Loading|Opening/.test([...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent).join(" ")), undefined, { timeout: 45000 });
  const imported = await page.evaluate(async (file) => {
    const blob = await (await fetch(file)).blob(), seen = [], frames = [];
    let last = performance.now(), running = true;
    const tick = () => { const now = performance.now(); frames.push(now - last); last = now; if (running) requestAnimationFrame(tick); };
    tick();
    const data = new DataTransfer();
    data.items.add(new File([blob], file.split("/").pop()));
    const canvas = [...document.querySelectorAll("canvas")].sort((a, b) => b.clientWidth - a.clientWidth)[0], box = canvas.getBoundingClientRect(), start = performance.now();
    for (const type of ["dragenter", "dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, composed: true, dataTransfer: data, clientX: box.x + box.width / 2, clientY: box.y + box.height / 2 }));
    let saved;
    while (performance.now() - start < 60000 && saved === undefined) {
      await new Promise((resolve) => setTimeout(resolve, 50));
      const text = [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent.trim()).filter(Boolean).join(" | ");
      if (seen.at(-1)?.[1] !== text) seen.push([Math.round(performance.now() - start), text]);
      if (text.includes("Saved in this browser")) saved = Math.round(performance.now() - start);
    }
    running = false;
    return { savedMs: saved, worstFrameGapMs: Math.round(Math.max(...frames)), seen: seen.slice(0, 12) };
  }, path);
  console.log("import", JSON.stringify(imported));
  await page.waitForTimeout(3000);
  if (shots) await page.screenshot({ path: `${shots}/imported.jpg`, quality: 60 });
  const start = Date.now();
  await page.reload();
  await page.getByText("Saved in this browser.", { exact: true }).first().waitFor({ state: "attached", timeout: 60000 });
  const saved = Date.now() - start;
  await page.waitForFunction(() => !/Rebuilding|Opening your saved/.test([...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent).join(" ")) && ![...document.querySelectorAll("[role=progressbar]")].some((node) => node.offsetParent !== null), undefined, { timeout: 60000 });
  console.log("reopen", JSON.stringify({ savedStateMs: saved, coverGoneMs: Date.now() - start }), await page.evaluate(status));
  if (shots) await page.screenshot({ path: `${shots}/reopened.jpg`, quality: 60 });
  console.log(logs.slice(0, 8).join("\n"));
} finally { await close(); }
