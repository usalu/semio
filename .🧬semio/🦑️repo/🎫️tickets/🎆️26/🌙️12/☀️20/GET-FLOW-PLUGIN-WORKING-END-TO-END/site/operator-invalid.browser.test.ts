import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { Scanner } from "@tailwindcss/oxide";
import Ajv from "ajv";
import { chromium, webkit } from "playwright";

const input = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🎛️operator-inputs");
const owner = join(input, "🖱️editors/🟦️.tsx");
const translations = resolve("🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts");
const fixture = await Bun.file(join(input, "🧫️fixtures/invalid.cases.json")).json();
const schema = await Bun.file(join(input, "🧫️fixtures/invalid.schema.json")).json();

test("the real operator editor visibly explains an invalid value and clears it on correction", async () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  const css = await compile('@import "tailwindcss" source(none);', { base: process.cwd(), onDependency() {} });
  const scanner = new Scanner({ sources: [] });
  const sheet = css.build(scanner.scanFiles([{ content: await readFile(owner, "utf8"), extension: "tsx" }]));
  const generated = join(import.meta.dir, "..", "🗑️generated"); await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "operator-browser-"));
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  let server: ReturnType<typeof Bun.serve> | undefined;
  try {
    const entry = join(root, "browser.tsx");
    await writeFile(entry, [
      'import { createElement } from "react";',
      'import { createRoot } from "react-dom/client";',
      'import { computeAccessibleDescription } from "dom-accessibility-api";',
      'import { OperatorInputEditors } from ' + JSON.stringify(owner) + ';',
      'import { contentHostsDe, contentHostsEn } from ' + JSON.stringify(translations) + ';',
      'const fixtures = ' + JSON.stringify(fixture) + ';',
      'const row = fixtures.cases.find(item => item.language === new URL(location.href).searchParams.get("lang"));',
      'const catalog = row.language === "de" ? contentHostsDe : contentHostsEn;',
      'const labels = { edit:row.edit, apply:row.apply, reset:row.reset, tooLarge:row.tooLarge, invalid:catalog.nodeGraph.inputInvalid.label.normal };',
      'const editor = { key:"n/value", nodeId:"n", port:"value", kind:"number", name:"Value", value:2, choices:[], accept:[], left:0, top:0, width:100, height:20 };',
      'window.writes=[]; window.description=element=>computeAccessibleDescription(element); document.documentElement.lang=row.language;',
      'createRoot(document.querySelector("#graph")).render(createElement(OperatorInputEditors, { editors:[editor], labels, size:{w:440,h:200}, onSet:(...args)=>window.writes.push(args) }));',
    ].join("\n"));
    const built = await Bun.build({ entrypoints: [entry], target: "browser", external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"], define: { "process.env.NODE_ENV": JSON.stringify("production"), "import.meta.vitest": "undefined" } });
    const output = built.outputs.find(file => file.path.endsWith(".js"));
    if (!built.success || !output) throw new AggregateError(built.logs, "operator bundle failed");
    const script = await output.text();
    server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
      switch (new URL(request.url).pathname) {
        case "/browser.js": return new Response(script, { headers: { "content-type": "application/javascript" } });
        case "/browser.css": return new Response(sheet, { headers: { "content-type": "text/css" } });
        default: return new Response('<!doctype html><link rel="stylesheet" href="/browser.css"><main id="graph" style="position:relative;width:440px;height:200px"></main><script type="module" src="/browser.js"></script>', { headers: { "content-type": "text/html" } });
      }
    } });
    const engine = process.env.SEMIO_FLOW_TEST_BROWSER_ENGINE ?? "chromium";
    if (engine !== "chromium" && engine !== "webkit") throw Error("Unsupported test browser engine");
    browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    const page = await browser.newPage({ viewport: { width: 640, height: 360 } }), failures: string[] = [];
    page.on("pageerror", error => failures.push(error.message));
    page.on("requestfailed", request => failures.push(`${request.url()}: ${request.failure()?.errorText}`));
    for (const row of fixture.cases) {
      await page.goto(new URL("?lang=" + row.language, server.url).href);
      const trigger = page.getByRole("button", { name: `${row.edit.replace("{{name}}", "Value")}: 2` });
      await trigger.waitFor({ state: "visible" });
      await page.keyboard.press("Tab");
      if (engine === "webkit" && !await trigger.evaluate(element => element === document.activeElement)) {
        console.log(`${row.language}: plain Tab skipped the operator button; trying native Option+Tab`);
        await page.keyboard.press("Alt+Tab");
      }
      expect(await trigger.evaluate(element => element === document.activeElement)).toBe(true);
      await page.keyboard.press("Enter");
      const field = page.getByRole("textbox", { name: row.edit.replace("{{name}}", "Value") });
      expect(await field.evaluate(element => element === document.activeElement)).toBe(true);
      await page.keyboard.press("ControlOrMeta+A"); await page.keyboard.type(row.bad); await page.keyboard.press("Enter");
      const alert = page.getByRole("alert"); await alert.waitFor({ state: "visible" });
      expect(await alert.textContent()).toBe(row.invalid);
      expect(await field.getAttribute("aria-invalid")).toBe("true");
      expect(await field.evaluate(element => (window as any).description(element))).toBe(row.invalid);
      expect(await page.evaluate(() => (window as any).writes)).toEqual([]);
      const rect = await alert.boundingBox(); expect(rect?.width).toBeGreaterThan(0); expect(rect?.height).toBeGreaterThan(0);
      await page.keyboard.press("Tab"); expect(await alert.isVisible()).toBe(true);
      expect(await field.evaluate(element => (window as any).description(element))).toBe(row.invalid);
      await field.focus(); await page.keyboard.press("ControlOrMeta+A"); await page.keyboard.type(row.good);
      expect(await field.getAttribute("aria-invalid")).toBe("false");
      expect(await field.getAttribute("aria-describedby")).toBeNull();
      expect(await page.getByRole("alert").count()).toBe(0);
      expect(await field.evaluate(element => (window as any).description(element))).toBe("");
      await page.keyboard.press("Enter");
      expect(await page.evaluate(() => (window as any).writes)).toEqual([["n", "value", row.expected]]);
      expect(await trigger.evaluate(element => element === document.activeElement)).toBe(true);
    }
    expect(failures).toEqual([]);
  } finally {
    await browser?.close(); server?.stop(true); await rm(root, { recursive: true, force: true });
  }
}, 30_000);
