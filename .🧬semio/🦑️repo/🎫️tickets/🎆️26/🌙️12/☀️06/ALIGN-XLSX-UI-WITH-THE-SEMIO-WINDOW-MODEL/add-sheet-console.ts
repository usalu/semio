/** 🧷 Presses the navigator's Add worksheet button once with runtime diagnostics armed and writes the whole console to 🗑️generated/journey/add-sheet-console.log. */
import {writeFileSync, mkdirSync} from "node:fs";
import {join} from "node:path";
import {session} from "./xlsx-window-model-harness.ts";

const url = process.argv.find(a => a.startsWith("--url="))?.slice(6) ?? "http://127.0.0.1:6272/";
const route = process.argv.includes("--palette") ? "palette" : "button";
const out = join(import.meta.dir, "🗑️generated/journey");
mkdirSync(out, {recursive: true});
const s = await session("en", url, join(out, "add-sheet-console"));
const lines: string[] = [];
s.page.on("console", m => lines.push(`${m.type()}: ${m.text()}`));
await s.page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
await s.boot();
const button = s.page.getByRole("button", {name: /^Add worksheet /});
await button.waitFor({timeout: 120_000});
const mark = lines.length;
if (route === "button") await button.click();
else console.log("palette route not scripted");
await s.page.waitForTimeout(20_000);
const names = await s.page.getByRole("treeitem").allInnerTexts();
writeFileSync(join(out, `add-sheet-console-${route}.log`), lines.slice(mark).join("\n"));
console.log(`route=${route} lines=${lines.length - mark} tree=${JSON.stringify(names.map(n => n.split("\n")[0]))}`);
await s.browser.close();
