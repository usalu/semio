import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import { chromium } from "playwright";
/** 🕹️ Long-running browser session: POST a JS snippet, it runs with page, context, h and returns a JSON result plus every new console/page/network message. */
const { serveStaticSite, closeStaticSite } = await import(resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts"));
const [folder, out, control] = process.argv.slice(2);
const { server, origin } = await serveStaticSite(folder);
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader", "--use-angle=metal", "--enable-gpu"], channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
let messages: string[] = [], context: any, page: any, action = "boot";
const note = (line: string) => messages.push(`[${action}] ${line}`);
const open = async (options: any = {}) => {
  if (context) await context.close();
  context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true, ...options });
  await context.addInitScript(() => {
    (window as any).showSaveFilePicker = async (o: any) => {
      const parts: any[] = [];
      return { name: o?.suggestedName, createWritable: async () => ({ write: async (c: any) => void parts.push(c?.slice ? c.slice() : c), abort: async () => {}, close: async () => {
        const reader = new FileReader();
        reader.onload = () => { (window as any).__saved = { name: o?.suggestedName, data: (reader.result as string).split(",")[1] }; };
        reader.readAsDataURL(new Blob(parts));
      } }) };
    };
  });
  context.on("requestfailed", (r: any) => note(`FAILED ${decodeURIComponent(r.url())} ${r.failure()?.errorText}`));
  context.on("response", (r: any) => { if (r.status() >= 400) note(`HTTP ${r.status()} ${decodeURIComponent(r.url())}`); });
  context.on("page", (p: any) => watch(p));
  page = await context.newPage();
};
const watch = (p: any) => {
  p.on("pageerror", (e: any) => note(`PAGEERROR ${(e.stack ?? e.message).slice(0, 900)}`));
  p.on("console", (m: any) => { if (["error", "warning"].includes(m.type()) || /panic|refus|fail/i.test(m.text())) note(`CONSOLE ${m.type()} ${m.text().slice(0, 600)}`); });
};
const h = {
  origin, out,
  open,
  start: async () => { const t = Date.now(); await page.goto(origin); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); return Date.now() - t; },
  sleep: (ms: number) => page.waitForTimeout(ms),
  shot: async (name: string) => { await page.screenshot({ path: `${out}/${name}.png` }); return name; },
  text: async () => (await page.locator("body").innerText()),
  aria: async (selector = "body") => page.locator(selector).first().ariaSnapshot(),
  canvas: () => page.locator('[data-surface-role] canvas').first(),
  drop: async (path: string, selector = "[data-surface-role] canvas") => page.evaluate(([name, data, sel]: any) => {
    const transfer = new DataTransfer();
    transfer.items.add(new File([Uint8Array.from(atob(data), (c) => c.charCodeAt(0))], name));
    const target = document.querySelector(sel) ?? document.querySelector(".semio-world-3d-host") ?? document.body;
    for (const type of ["dragenter", "dragover", "drop"]) target.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer }));
    return target.tagName + "." + (target as any).className;
  }, [basename(path), readFileSync(path).toString("base64"), selector]),
  saved: async (trigger: () => Promise<any>, name: string, timeout = 30000) => {
    await page.evaluate(() => { (window as any).__saved = undefined; });
    const download = page.waitForEvent("download", { timeout }).then(async (d: any) => ({ name: d.suggestedFilename(), bytes: readFileSync(await d.path()) }), () => undefined);
    await trigger();
    const dialog = page.waitForFunction(() => (window as any).__saved, undefined, { timeout }).then(async (j: any) => { const v = await j.jsonValue(); return { name: v.name, bytes: Buffer.from(v.data, "base64") }; }, () => undefined);
    const got: any = await Promise.race([download, dialog]) ?? await download ?? await dialog;
    if (!got) return "NOTHING SAVED";
    writeFileSync(`${out}/${name}`, got.bytes);
    return { suggested: got.name, size: got.bytes.length, path: `${out}/${name}` };
  },
};
await open();
const AsyncFunction = (async () => {}).constructor as any;
const web = Bun.serve({ port: 0, idleTimeout: 255, fetch: async (request) => {
  const code = await request.text();
  action = request.headers.get("x-action") ?? "?";
  if (code === "QUIT") { setTimeout(async () => { await browser.close(); await closeStaticSite(server); process.exit(0); }, 50); return new Response("bye"); }
  let result: any, error: string | undefined;
  const started = Date.now();
  try { result = await new AsyncFunction("page", "context", "h", "browser", code)(page, context, h, browser); } catch (e: any) { error = String(e.message ?? e).slice(0, 1500); }
  const drained = [...new Set(messages)].slice(0, 40); messages = [];
  return new Response(`ms=${Date.now() - started}\n${error ? `ERROR ${error}\n` : ""}${typeof result === "string" ? result : JSON.stringify(result, null, 1) ?? ""}\n${drained.length ? `--- messages\n${drained.join("\n")}` : ""}`);
} });
writeFileSync(control, String(web.port));
console.log("listening", web.port);
