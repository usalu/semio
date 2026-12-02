import {mkdirSync} from "node:fs";
import {join} from "node:path";
import {session} from "./e2e-harness.ts";
const out = join(import.meta.dir, "🗑️generated/boot-errors"); mkdirSync(out, {recursive: true});
const s = await session("en", process.argv[2] ?? "http://127.0.0.1:6073/", out);
s.page.on("console", m => { if (m.type() === "error" || m.type() === "warning") console.log("CONSOLE", m.type(), m.text().slice(0, 500)); });
s.page.on("pageerror", e => console.log("PAGEERROR", String(e).slice(0, 600)));
s.page.on("requestfailed", r => console.log("REQFAIL", r.url().slice(-120)));
s.page.on("response", r => { if (r.status() >= 400) console.log("HTTP", r.status(), r.url().slice(-140)); });
try { await s.boot(); } catch (e) { console.log("ERR", String(e).slice(0, 200)); }
await s.browser.close().catch(() => undefined);
