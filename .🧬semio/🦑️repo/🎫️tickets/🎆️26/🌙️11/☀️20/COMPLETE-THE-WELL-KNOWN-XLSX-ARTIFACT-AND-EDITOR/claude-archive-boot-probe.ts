import {join} from "node:path";
import {session} from "./e2e-harness.ts";
const s = await session("en", process.argv[2] ?? "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/claude-archive-save"));
s.page.on("console", m => { if (m.type() === "error" || m.type() === "warning") console.log(`${m.type()}: ${m.text().slice(0, 1500)}`); });
s.page.on("pageerror", e => console.log("pageerror: " + (e.stack ?? e.message).slice(0, 1500)));
try { await s.boot(); console.log("booted"); } catch (e) { console.log("boot failed", String(e).slice(0, 200)); }
await s.browser.close().catch(() => undefined);
