import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { Scanner } from "@tailwindcss/oxide";
import Ajv from "ajv";
import { chromium } from "playwright";

const outline = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/♿️outline");
const owner = join(outline, "🟦️.tsx");
const fixture = await Bun.file(join(outline, "🧪️tests", "paging.cases.json")).json();
const schema = await Bun.file(join(outline, "🧪️tests", "paging.schema.json")).json();

test("the compiled graph connection pager appears and retains focus under native keyboard input", async () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  const css = await compile('@import "tailwindcss" source(none);', { base: process.cwd(), onDependency() {} });
  const scanner = new Scanner({ sources: [] });
  const sheet = css.build(scanner.scanFiles([{ content: await readFile(owner, "utf8"), extension: "tsx" }]));
  const generated = join(import.meta.dir, "..", "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "outline-browser-"));
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  let server: ReturnType<typeof Bun.serve> | undefined;
  try {
    const entry = join(root, "browser.tsx");
    await writeFile(entry, [
      'import { createElement } from "react";',
      'import { createRoot } from "react-dom/client";',
      'import { GraphAccessibleOutline } from ' + JSON.stringify(owner) + ';',
      'const root = createRoot(document.querySelector("#graph"));',
      'const fixtures = ' + JSON.stringify(fixture) + ';',
      'const row = fixtures.cases.find(item => item.language === new URL(location.href).searchParams.get("lang"));',
      'const labels = { nodes:"nodes", wires:row.wires, problems:"problems", input:"input", output:"output", open:"open", value:"value", result:"result", items:"items", more:"more", previous:row.previous, next:row.next, of:row.of, all:"all", kinds:{ node:"node" }, states:{ ok:"ok", queued:"queued", computing:"computing", error:"error", blocked:"blocked", skipped:"skipped" } };',
      'const scene = { nodes:[], edges:Array.from({ length:fixtures.connections }, (_,at) => ({ id:"e"+at, sourceNodeId:"s"+at, sourcePortId:"out", targetNodeId:"t"+at, targetPortId:"in" })), viewport:{ x:0, y:0, zoom:1 } };',
      'document.documentElement.lang = row.language;',
      'root.render(createElement(GraphAccessibleOutline, { scene, labels, onFocusNode() {} }));',
    ].join("\n"));
    const built = await Bun.build({ entrypoints: [entry], target: "browser", external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"], define: { "process.env.NODE_ENV": JSON.stringify("production"), "import.meta.vitest": "undefined" } });
    const output = built.outputs.find(file => file.path.endsWith(".js"));
    if (!built.success || !output) throw new AggregateError(built.logs, "outline bundle failed");
    const script = await output.text();
    server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
      switch (new URL(request.url).pathname) {
        case "/browser.js": return new Response(script, { headers: { "content-type": "application/javascript" } });
        case "/browser.css": return new Response(sheet, { headers: { "content-type": "text/css" } });
        default: return new Response('<!doctype html><link rel="stylesheet" href="/browser.css"><main id="graph" style="position:relative;width:440px;height:200px"></main><button>After graph</button><script type="module" src="/browser.js"></script>', { headers: { "content-type": "text/html" } });
      }
    } });
    browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    const page = await browser.newPage({ viewport: { width: 640, height: 360 } });
    const failures: string[] = [];
    page.on("pageerror", error => failures.push(error.message));
    for (const row of fixture.cases) {
      await page.goto(new URL("?lang=" + row.language, server.url).href);
      const pager = page.getByRole("group", { name: row.wires });
      const previous = pager.getByRole("button", { name: row.previous });
      const next = pager.getByRole("button", { name: row.next });
      const list = page.getByRole("list", { name: row.wires });
      const measure = () => pager.evaluate(element => {
        const { x, y, width, height } = element.getBoundingClientRect();
        const { position, overflow } = getComputedStyle(element);
        return { x, y, width, height, position, overflow };
      });
      expect(await list.getByRole("listitem").count(), row.language).toBe(fixture.connections - 1);
      expect(await measure(), row.language).toMatchObject({ width: 1, height: 1, position: "absolute", overflow: "hidden" });
      await page.keyboard.press("Tab");
      expect(await previous.evaluate(element => element === document.activeElement)).toBe(true);
      const visible = await measure();
      expect(visible).toMatchObject({ x: 0, y: 0, position: "absolute", overflow: "visible" });
      expect(visible.width).toBeGreaterThan(30);
      expect(visible.height).toBeGreaterThan(12);
      await page.keyboard.press("Tab");
      expect(await next.evaluate(element => element === document.activeElement)).toBe(true);
      await page.keyboard.press("Enter");
      expect(await pager.textContent()).toContain(row.second);
      expect(await list.getByRole("listitem").count()).toBe(1);
      expect(await next.getAttribute("aria-disabled")).toBe("true");
      expect(await next.evaluate(element => element === document.activeElement)).toBe(true);
      await page.keyboard.press("Enter");
      expect(await pager.textContent()).toContain(row.second);
      await page.keyboard.press("Shift+Tab");
      await page.keyboard.press("Enter");
      expect(await previous.evaluate(element => element === document.activeElement)).toBe(true);
      expect(await pager.textContent()).toContain(row.first);
      await page.keyboard.press("Tab");
      await page.keyboard.press("Tab");
      expect(await page.getByRole("button", { name: "After graph" }).evaluate(element => element === document.activeElement)).toBe(true);
      expect(await measure()).toMatchObject({ width: 1, height: 1, overflow: "hidden" });
    }
    expect(failures).toEqual([]);
  } finally {
    await browser?.close();
    server?.stop(true);
    await rm(root, { recursive: true, force: true });
  }
}, 20_000);
