import { mkdir, rm, rmdir } from "node:fs/promises";
import { resolve, join } from "node:path";
import { chromium, expect } from "@playwright/test";

const engine = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements");
const generated = join(import.meta.dirname, "🗑️generated");
const directory = join(generated, "held");
const source = join(directory, "entry.ts");
const entry = `
import { createElement, useEffect, useRef } from "react";
import { createRoot } from "react-dom/client";
import { createInputBarrierV1, heldQueueOfV1 } from ${JSON.stringify(join(engine, "🚦️input-order/🟦️.ts"))};
import { useShellHeldControlsV1 } from ${JSON.stringify(join(engine, "🏛️ShellHost/🚦️held-controls/🟦️.ts"))};
const barrier = createInputBarrierV1();
const counter = { clicks: 0, notices: [], veto: false, ready: false };
let finish;
window.heldHarness = {
  counter,
  begin() { barrier.track("startTool", "user", new Promise(resolve => { finish = resolve; })); },
  settle() { finish({ kind: "applied" }); },
  idle() { return !barrier.busy() && heldQueueOfV1(barrier).held.size() === 0; }
};
function Harness() {
  const root = useRef(null);
  useShellHeldControlsV1(root, "en", notice => counter.notices.push(notice), barrier);
  useEffect(() => { counter.ready = true; }, []);
  return createElement("div", { ref: root }, createElement("button", {
    type: "button",
    onClick: () => { counter.clicks += 1; },
    onKeyDown: event => { if (counter.veto) event.preventDefault(); }
  }, "Previous match"));
}
createRoot(document.getElementById("root")).render(createElement(Harness));
`;
await mkdir(directory, { recursive: true });
try {
  await Bun.write(source, entry);
  const output = await Bun.build({ entrypoints: [source], target: "browser", format: "iife", write: false, define: { "process.env.NODE_ENV": JSON.stringify("production") } });
  if (!output.success) throw new Error(output.logs.map(log => log.message).join("\n"));
  const text = await output.outputs[0]!.text();
  const browser = await chromium.launch({ channel: "chromium", headless: true });
  try {
    const page = await browser.newPage();
    await page.setContent('<main id="root"></main>');
    await page.addScriptTag({ content: text });
    const button = page.getByRole("button", { name: "Previous match" });
    await expect(button).toBeVisible();
    await expect.poll(() => page.evaluate(() => (globalThis as any).heldHarness.counter.ready)).toBe(true);
    const count = () => page.evaluate(() => (globalThis as any).heldHarness.counter.clicks);
    const begin = () => page.evaluate(() => (globalThis as any).heldHarness.begin());
    const settle = async () => {
      await page.evaluate(() => (globalThis as any).heldHarness.settle());
      await expect.poll(() => page.evaluate(() => (globalThis as any).heldHarness.idle())).toBe(true);
    };
    await button.focus();
    await begin();
    await page.keyboard.press("Enter");
    expect(await count()).toBe(0);
    await settle();
    await expect.poll(count).toBe(1);
    await begin();
    await page.evaluate(() => { (globalThis as any).heldHarness.counter.veto = true; });
    await button.press("Enter");
    await settle();
    expect(await count()).toBe(1);
    await begin();
    await page.evaluate(() => { const app = (globalThis as any).heldHarness; app.counter.veto = false; });
    await button.press("Enter");
    await button.evaluate(node => node.setAttribute("aria-disabled", "true"));
    await settle();
    expect(await count()).toBe(1);
    await begin();
    await button.evaluate(node => {
      node.removeAttribute("aria-disabled");
      node.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", cancelable: true, bubbles: true }));
    });
    await settle();
    expect(await count()).toBe(1);
    await button.press("Enter");
    await expect.poll(count).toBe(2);
    console.log("The real React held-controls hook delivered trusted native Enter once, honored cancellation and aria-disabled, and ignored synthetic activation.");
  } finally { await browser.close(); }
} finally {
  await rm(directory, { recursive: true, force: true });
  try { await rmdir(generated); } catch (error) {
    if (!["ENOENT", "ENOTEMPTY"].includes((error as NodeJS.ErrnoException).code ?? "")) throw error;
  }
}
