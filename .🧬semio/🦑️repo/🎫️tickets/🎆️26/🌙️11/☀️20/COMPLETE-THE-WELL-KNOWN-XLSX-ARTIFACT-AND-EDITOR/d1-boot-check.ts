import {session} from "./e2e-harness.ts";
import {join} from "node:path";
const s = await session("en", "http://127.0.0.1:6072/", join(import.meta.dir, "🗑️generated/e2e/boot-check"));
s.page.on("response", r => { if (r.status() >= 400) console.log("HTTP", r.status(), r.url().slice(0, 200)); });
s.page.on("crash", () => console.log("PAGE CRASH"));
s.page.on("close", () => console.log("PAGE CLOSE"));
s.page.on("console", m => console.log("C", m.type(), m.text().slice(0, 300)));
try { await s.boot(); console.log("BOOT OK"); } catch (e) { console.log("BOOT ERR", String(e).slice(0, 200)); } finally { await s.browser.close().catch(() => undefined); }
