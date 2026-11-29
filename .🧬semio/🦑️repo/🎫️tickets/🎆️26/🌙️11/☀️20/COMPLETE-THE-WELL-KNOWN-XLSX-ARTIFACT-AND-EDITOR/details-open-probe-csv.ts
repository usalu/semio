import {session} from "./e2e-harness.ts";

import {join} from "node:path";
const s = await session("en", process.argv[2] ?? "http://127.0.0.1:6073/", join(import.meta.dir, "🗑️generated/details/open-probe-csv"));
s.page.on("console", m => { const t = m.text(); if (!t.startsWith("semio dev")) console.log("C", m.type(), t.slice(0, 500)); });
s.page.on("pageerror", e => console.log("PAGEERROR", String(e).slice(0, 500)));
try { await s.boot(); const r = await s.openViaPicker(new TextEncoder().encode("a,b\n1,2\n"), "t.csv"); console.log("OPENED", JSON.stringify(r).slice(0, 1500)); console.log("NOTICES", JSON.stringify((await s.notices()).slice(-5)).slice(0, 1500)); } catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
