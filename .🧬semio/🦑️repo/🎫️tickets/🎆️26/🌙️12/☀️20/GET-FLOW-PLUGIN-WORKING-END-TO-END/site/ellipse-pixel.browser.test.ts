import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const diagnostic = fileURLToPath(new URL("./ellipse-pixel-diagnostic.ts", import.meta.url));

test("the production Canvas2D session paints the authored ellipse", async () => {
  const generated = join(import.meta.dir, "..", "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "ellipse-pixel-")), entry = join(root, "browser.ts");
  let server: ReturnType<typeof Bun.serve> | undefined;
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    await writeFile(entry, `import { inspectEllipsePixels } from ${JSON.stringify(diagnostic)}; Object.assign(window, { inspectEllipsePixels });`);
    const built = await Bun.build({ entrypoints: [entry], target: "browser", define: { "import.meta.vitest": "undefined", "process.env.NODE_ENV": JSON.stringify("production") }, minify: { syntax: true }, external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"] });
    if (!built.success) throw new AggregateError(built.logs, "ellipse diagnostic bundle failed");
    const script = await built.outputs[0]!.text();
    server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
      return new URL(request.url).pathname === "/browser.js"
        ? new Response(script, { headers: { "content-type": "application/javascript" } })
        : new Response("<style>body{margin:0}</style><script type=module src=/browser.js></script>", { headers: { "content-type": "text/html" } });
    } });
    browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    const page = await browser.newPage({ viewport: { width: 320, height: 240 }, deviceScaleFactor: 1 });
    const failures: string[] = [];
    page.on("pageerror", error => failures.push(error.message));
    page.on("console", event => { if (event.type() === "error") failures.push(event.text()); });
    await page.goto(server.url.href);
    await page.waitForFunction(() => typeof (window as unknown as { inspectEllipsePixels?: unknown }).inspectEllipsePixels === "function");
    const result = await page.evaluate(() => (window as unknown as { inspectEllipsePixels(): Promise<{ inside: number; outside: number }> }).inspectEllipsePixels());
    expect(result.inside).toBeGreaterThanOrEqual(100);
    expect(result.outside).toBe(0);
    expect(failures).toEqual([]);
  } finally {
    await browser?.close();
    server?.stop(true);
    await rm(root, { force: true, recursive: true });
  }
}, 30_000);
