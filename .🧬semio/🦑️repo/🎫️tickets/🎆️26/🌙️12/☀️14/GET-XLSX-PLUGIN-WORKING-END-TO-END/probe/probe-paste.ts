/** 🔬️ What Cmd+V, a broken formula, a row insert and a merge do on the served XLSX pane. Usage: `bun probe-paste.ts` */
import { join } from "node:path";
import { session } from "../xlsx-window-model-harness.ts";

const s = await session("en", "http://127.0.0.1:6272/", join(import.meta.dir, "../🗑️generated/pane/probe"));
const { page } = s;
await page.context().grantPermissions(["clipboard-read", "clipboard-write"], { origin: "http://127.0.0.1:6272" });
page.on("console", (message) => { const text = message.text(); if ((message.type() === "error" || message.type() === "warning" || text.startsWith("[probe]")) && !/DevTools|stallprobe/.test(text)) console.log(`${Date.now() % 100000} ${message.type()} ${text.slice(0, 600)}`); });
await page.addInitScript(() => {
  const original = Event.prototype.preventDefault;
  Event.prototype.preventDefault = function (this: Event) {
    const key = (this as KeyboardEvent).key;
    if (this.type === "keydown" && key === "v" && (this as KeyboardEvent).metaKey) console.log("[probe] prevented by", new Error().stack!.split("\n").slice(2, 6).map((line) => line.trim().replace(/http:.*engine\//, "")).join(" <- "));
    original.call(this);
  };
  for (const type of ["keydown", "paste", "beforeinput"]) window.addEventListener(type, (event) => {
    const key = (event as KeyboardEvent).key;
    if (type === "keydown" && !(event as KeyboardEvent).metaKey) return;
    setTimeout(() => console.log("[probe]", type, key ?? "", "target", (event.target as Element)?.tagName, (event.target as Element)?.closest?.('[role="gridcell"]') ? "in-cell" : "", "prevented", event.defaultPrevented), 0);
  }, true);
});
await s.boot();
const cell = (row: number) => page.locator(`[data-table-row-index="${row}"] [role="gridcell"][data-table-column-index="0"]`);
const text = (row: number) => cell(row).evaluate((element) => element.querySelector("input")?.value ?? element.textContent);
await cell(0).click();
await page.waitForTimeout(1500);
await page.evaluate(() => navigator.clipboard.writeText("1.5\t2.25\t=A1+B1"));
await page.keyboard.press("Meta+v");
await page.waitForTimeout(5000);
console.log("[probe] after paste A1", await text(0), "notices", JSON.stringify(await s.notices()));
await s.shot("paste-broken");
await s.browser.close();
