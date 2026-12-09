import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/lat/", import.meta.url));
const app = { ...APPS["3d"] };
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out, shots: out });
await x.init();
const cdp = await x.context.newCDPSession(x.page);
const scripts = [];
cdp.on("Debugger.scriptParsed", s => { if (/tree-windows|%F0%9F%8C%B3|ShellHelpers/.test(decodeURIComponent(s.url) + s.url)) scripts.push(s); });
await cdp.send("Debugger.enable"); await cdp.send("Runtime.enable");
const logs = [];
cdp.on("Runtime.consoleAPICalled", e => { if (e.args[0]?.value === "LATBP") logs.push([Date.now(), ...e.args.slice(1).map(a => a.value)]); });
try {
  console.log("boot", await x.boot(150000));
  await x.page.waitForTimeout(1500);
  let target;
  for (const s of scripts) { const src = (await cdp.send("Debugger.getScriptSource", { scriptId: s.scriptId })).scriptSource; const lines = src.split("\n"); const i = lines.findIndex(l => /reportWindows: \(bodyKey, requests, rows\) =>/.test(l)); if (i >= 0) { target = { s, i, line: lines[i] }; break; } }
  console.log("target", target ? target.s.url.slice(-60) + " line " + target.i : "none", scripts.length);
  await cdp.send("Debugger.setBreakpoint", { location: { scriptId: target.s.scriptId, lineNumber: target.i + 1 }, condition: "(console.log('LATBP', 'report', bodyKey.slice(-8), rows, JSON.stringify(requests.map(r => [r.nodeKey.slice(-14), r.offset, r.rows]))), false)" });
  await x.page.waitForTimeout(1200);
  console.log("calls", logs.length);
  for (const l of logs.slice(0, 8)) console.log(l.slice(1).join(" "));
} catch (e) { console.log("ERR", e.stack.slice(0, 300)); } finally { await browser.close(); }
