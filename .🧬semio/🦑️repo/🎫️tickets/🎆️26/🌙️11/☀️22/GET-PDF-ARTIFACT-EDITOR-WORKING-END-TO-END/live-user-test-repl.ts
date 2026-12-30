import { join } from "node:path";
import { servePagesStatic } from "./serve-pages-static.ts";

/** 🕹️ Interactive driver for the live user test: serves the published build read-only and evaluates posted snippets against one headless Chromium. */
const server = await servePagesStatic(process.env.PDF_LIVE_SITE ?? "/Users/ueli/Documents/pdf.semio-tech.com", 6391);
process.env.PDF_PANE_URL = server.url.href;
process.env.PDF_JOURNEY_OUT = process.env.PDF_LIVE_OUT ?? "live-user-test";
const kit = await import("./journey-kit.ts");
const state: Record<string, any> = { kit, url: server.url.href, out: kit.out, join };
const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
Bun.serve({
  hostname: "127.0.0.1", port: 6392, idleTimeout: 0,
  async fetch(request) {
    const code = await request.text();
    const logs: unknown[] = [];
    try {
      const value = await new AsyncFunction("S", "log", code)(state, (...entry: unknown[]) => logs.push(entry.length > 1 ? entry : entry[0]));
      return Response.json({ value, logs });
    } catch (error) {
      return Response.json({ error: String((error as Error).stack ?? error).slice(0, 2500), logs });
    }
  },
});
console.log("REPL ready", server.url.href);
