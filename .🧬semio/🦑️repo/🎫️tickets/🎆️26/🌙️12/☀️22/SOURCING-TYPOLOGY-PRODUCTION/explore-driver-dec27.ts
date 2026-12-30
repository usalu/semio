/** 🕹️ Keeps one Chromium open and evaluates posted snippets against it (one browser, many short steps). */
import { chromium } from "@playwright/test";
import { join } from "node:path";
const out = join(import.meta.dir, "🗑️generated", "explore");
const browser = await chromium.launch();
const state: any = { browser, faults: [] as string[] };
state.open = async (opts: { locale?: string; width?: number; height?: number; touch?: boolean; scheme?: "light" | "dark" } = {}) => {
  await state.context?.close();
  state.context = await browser.newContext({ locale: opts.locale ?? "en-US", viewport: { width: opts.width ?? 1600, height: opts.height ?? 1000 }, hasTouch: opts.touch, isMobile: opts.touch, colorScheme: opts.scheme, acceptDownloads: true });
  await state.watch(await state.context.newPage());
};
state.watch = async (page: any) => {
  state.page = page;
  page.on("pageerror", (e: Error) => state.faults.push(`pageerror ${e.message.slice(0, 300)}`));
  page.on("console", (m: any) => { if (["error", "warning"].includes(m.type())) state.faults.push(`console.${m.type()} ${m.text().slice(0, 300)}`); });
};
state.shot = async (name: string, opts: object = {}) => { await state.page.screenshot({ path: join(out, name + ".png"), ...opts }); return join(out, name + ".png"); };
state.boot = async () => { await state.page.goto("http://127.0.0.1:6391/", { waitUntil: "commit" }); await state.page.locator("tbody tr[data-row-id]").first().waitFor({ state: "visible", timeout: 240_000 }); await state.page.waitForTimeout(4000); };
const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
Bun.serve({ port: 6399, hostname: "127.0.0.1", idleTimeout: 255, async fetch(req) {
  const code = await req.text();
  try { const r = await new AsyncFunction("s", "page", code)(state, state.page); return new Response(typeof r === "string" ? r : JSON.stringify(r, null, 1) ?? "ok"); }
  catch (e: any) { return new Response("ERR " + String(e?.message ?? e).slice(0, 2000)); }
} });
console.log("ready");
