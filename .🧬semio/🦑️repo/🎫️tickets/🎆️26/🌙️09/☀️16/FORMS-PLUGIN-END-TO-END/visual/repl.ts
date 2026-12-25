/** 🕹️ One long-lived Chrome on the live Forms site; POST JavaScript to it and it runs with `page`, `context`, `browser` in scope: repl.ts [port] */
const { chromium } = await import("/Users/ueli/Documents/semio/node_modules/playwright/index.mjs");
const browser = await chromium.launch({ headless: true, channel: "chrome" });
const state: Record<string, any> = { browser, origin: "http://127.0.0.1:6059", errors: [] as string[] };
state.open = async (locale = "en-US", scheme = "light", width = 1440, height = 900) => {
  await state.context?.close();
  state.context = await browser.newContext({ locale, colorScheme: scheme, viewport: { width, height } });
  state.page = await state.context.newPage();
  state.page.on("pageerror", (e: Error) => state.errors.push(e.message));
  await state.page.goto(state.origin);
};
const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
Bun.serve({
  port: Number(process.argv[2] ?? 6191),
  hostname: "127.0.0.1",
  idleTimeout: 250,
  async fetch(request) {
    try {
      const result = await new AsyncFunction("state", "with (state) {\n" + (await request.text()) + "\n}")(state);
      return new Response(typeof result === "string" ? result : JSON.stringify(result, null, 1) ?? "ok");
    } catch (error) {
      return new Response("ERROR " + (error as Error).message, { status: 500 });
    }
  },
});
console.log("ready");
