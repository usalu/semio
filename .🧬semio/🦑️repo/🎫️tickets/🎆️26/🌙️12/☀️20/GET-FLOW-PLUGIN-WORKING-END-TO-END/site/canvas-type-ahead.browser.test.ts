import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { Scanner } from "@tailwindcss/oxide";
import { chromium, webkit } from "playwright";

const owner = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔤️type-ahead/🟦️.tsx");
const fixture = await Bun.file(join(owner, "..", "🧪️tests/escape.cases.json")).json();
const { contentHostsEn, contentHostsDe } = await import(resolve("🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts"));
const copyLabels = { en: contentHostsEn.host.textInputCopyFailed.label.normal, de: contentHostsDe.host.textInputCopyFailed.label.normal };
expect(contentHostsEn.nodeGraph.inputInvalid.label.normal).toBe("Invalid value");
expect(contentHostsDe.nodeGraph.inputInvalid.label.normal).toBe("Ungültiger Wert");

test("the real type-ahead retains then discards text and leaves another input alone", async () => {
  const css = await compile('@import "tailwindcss" source(none);', { base: process.cwd(), onDependency() {} });
  const scanner = new Scanner({ sources: [] });
  const sheet = css.build(scanner.scanFiles([{ content: await readFile(owner, "utf8"), extension: "tsx" }]));
  const generated = join(import.meta.dir, "..", "🗑️generated"); await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "canvas-escape-"));
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  let server: ReturnType<typeof Bun.serve> | undefined;
  try {
    const entry = join(root, "browser.tsx");
    await writeFile(entry, [
      'import { createElement, useRef } from "react";',
      'import { createRoot } from "react-dom/client";',
      'import { useCanvasTypeAheadV1 } from ' + JSON.stringify(owner) + ';',
      'const copyLabels=' + JSON.stringify(copyLabels) + ';',
      'function Harness() {',
      ' const surface=useRef(null), camera=useRef({x:0,y:0,zoom:1});',
      ' const ahead=useCanvasTypeAheadV1({surface,camera,ahead:{release:true,boxes:[]},editing:false,labels:{name:"Pending text",kept:"Text kept",retry:"Wait again",copy:"Copy",copyFailed:copyLabels[new URLSearchParams(location.search).get("lang") || "en"]}});',
      ' return createElement("div",{ref:surface,tabIndex:0,"data-surface":"",style:{position:"relative",width:440,height:200}},createElement("canvas",{width:440,height:150}),createElement("input",{"aria-label":"Other input",onKeyDown:e=>window.otherKeys.push({key:e.key,prevented:e.defaultPrevented})}),ahead.element);',
      '}',
      'window.otherKeys=[];createRoot(document.querySelector("#root")).render(createElement(Harness));',
    ].join("\n"));
    const built = await Bun.build({ entrypoints: [entry], target: "browser", external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"], define: { "process.env.NODE_ENV": JSON.stringify("production"), "import.meta.vitest": "undefined" } });
    const output = built.outputs.find(file => file.path.endsWith(".js"));
    if (!built.success || !output) throw new AggregateError(built.logs, "type-ahead bundle failed");
    const script = await output.text();
    server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
      switch (new URL(request.url).pathname) {
        case "/browser.js": return new Response(script, { headers: { "content-type": "application/javascript" } });
        case "/browser.css": return new Response(sheet, { headers: { "content-type": "text/css" } });
        default: return new Response('<!doctype html><link rel="stylesheet" href="/browser.css"><main id="root"></main><script type="module" src="/browser.js"></script>', { headers: { "content-type": "text/html" } });
      }
    } });
    const engine = process.env.SEMIO_FLOW_TEST_BROWSER_ENGINE ?? "chromium";
    if (engine !== "chromium" && engine !== "webkit") throw Error("Unsupported test browser engine");
    browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    const page = await browser.newPage({ viewport: { width: 640, height: 360 } }), failures: string[] = [];
    page.on("pageerror", error => failures.push(error.message));
    page.on("requestfailed", request => failures.push(`${request.url()}: ${request.failure()?.errorText}`));
    for (const row of fixture.cases) {
      await page.goto(server.url.href);
      const surface = page.locator("[data-surface]"), field = page.getByRole("textbox", { name: "Pending text", includeHidden: true }), other = page.getByRole("textbox", { name: "Other input" });
      await surface.waitFor({ state: "visible" });
      expect(await field.isVisible()).toBe(false);
      await page.keyboard.press("Tab"); expect(await surface.evaluate(element => element === document.activeElement)).toBe(true);
      await page.keyboard.press("Enter"); expect(await field.evaluate(element => element === document.activeElement)).toBe(true);
      await page.keyboard.type("abc"); await page.keyboard.press("Backspace"); expect(await field.inputValue()).toBe("ab");
      await page.keyboard.press("Escape");
      expect(await surface.evaluate(element => element === document.activeElement)).toBe(true);
      expect(await field.isVisible()).toBe(true); expect(await field.inputValue()).toBe("ab");
      expect(await page.getByRole("alert").textContent()).toBe("Text kept");
      if (row.focus === "retry") {
        await page.keyboard.press("Tab"); expect(await other.evaluate(element => element === document.activeElement)).toBe(true);
        const retry = page.getByRole("button", { name: "Wait again" });
        await page.keyboard.press("Tab");
        expect(await field.evaluate(element => element === document.activeElement)).toBe(true);
        await page.keyboard.press("Tab");
        if (engine === "webkit" && !await retry.evaluate(element => element === document.activeElement)) {
          console.log("plain Tab skipped the retry button; trying native Option+Tab from the other input");
          await field.focus(); await page.keyboard.press("Alt+Tab");
        }
        expect(await retry.evaluate(element => element === document.activeElement)).toBe(true);
      } else if (row.focus === "unrelated") {
        await page.keyboard.press("Tab"); expect(await other.evaluate(element => element === document.activeElement)).toBe(true);
        await page.keyboard.type("xyz"); await page.keyboard.press("Backspace"); expect(await other.inputValue()).toBe("xy");
      } else if (row.focus !== "canvas") throw Error(`Unknown fixture focus: ${row.focus}`);
      await page.keyboard.press("Escape");
      expect(await field.isVisible()).toBe(!row.discard);
      expect(await field.inputValue()).toBe(row.discard ? "" : "ab");
      if (row.discard) expect(await surface.evaluate(element => element === document.activeElement)).toBe(true);
      else {
        expect(await other.evaluate(element => element === document.activeElement)).toBe(true);
        expect(await other.inputValue()).toBe("xy");
        expect(await page.evaluate(() => (window as any).otherKeys.at(-1))).toEqual({ key: "Escape", prevented: false });
        await surface.focus(); await page.keyboard.press("Escape"); expect(await field.isVisible()).toBe(false);
      }
    }
    for (const { mode, lang } of [{ mode: "missing", lang: "en" }, { mode: "denied", lang: "de" }, { mode: "late", lang: "en" }] as const) {
      await page.goto(`${server.url.href}?lang=${lang}`);
      await page.evaluate(mode => {
        const value = mode === "missing" ? undefined : { writeText: () => mode === "denied" ? Promise.reject(new Error("denied")) : new Promise<void>((_, reject) => { (window as any).rejectCopy = reject; }) };
        Object.defineProperty(navigator, "clipboard", { configurable: true, value });
      }, mode);
      const surface = page.locator("[data-surface]"), field = page.getByRole("textbox", { name: "Pending text" }), other = page.getByRole("textbox", { name: "Other input" });
      await surface.waitFor({ state: "visible" }); await surface.focus(); await page.keyboard.press("Enter");
      await page.keyboard.type("alpha"); await page.keyboard.press("Escape");
      await page.keyboard.press("Tab"); expect(await other.evaluate(e => e === document.activeElement)).toBe(true);
      await page.keyboard.press("Tab"); expect(await field.evaluate(e => e === document.activeElement)).toBe(true);
      await page.keyboard.press("Tab"); expect(await page.getByRole("button", { name: "Wait again" }).evaluate(e => e === document.activeElement)).toBe(true);
      await page.keyboard.press("Tab"); const copy = page.getByRole("button", { name: "Copy" }); expect(await copy.evaluate(e => e === document.activeElement)).toBe(true);
      await page.keyboard.press("Enter");
      if (mode === "late") {
        await page.keyboard.press("Escape"); expect(await field.isVisible()).toBe(false);
        await page.keyboard.press("Enter"); await page.keyboard.type("alpha"); await page.keyboard.press("Escape");
        await page.evaluate(() => (window as any).rejectCopy(new Error("late denial")));
        await page.waitForTimeout(50);
        expect(await page.getByText(copyLabels[lang]).count()).toBe(0);
        expect(await surface.evaluate(e => e === document.activeElement)).toBe(true);
      } else {
        const alert = page.getByRole("alert").filter({ hasText: copyLabels[lang] });
        await alert.waitFor({ state: "visible" }); expect(await alert.isVisible()).toBe(true);
        expect(await copy.evaluate(e => e === document.activeElement)).toBe(true);
        expect(await field.getAttribute("aria-describedby")).toBe(await alert.getAttribute("id"));
        await page.keyboard.press("Shift+Tab"); await page.keyboard.press("Shift+Tab");
        expect(await field.evaluate(e => e === document.activeElement)).toBe(true);
        await page.keyboard.press(process.platform === "darwin" ? "Meta+A" : "Control+A");
        expect(await field.evaluate(e => (e as HTMLTextAreaElement).value.slice((e as HTMLTextAreaElement).selectionStart, (e as HTMLTextAreaElement).selectionEnd))).toBe("alpha");
      }
      expect(await field.inputValue()).toBe("alpha");
    }
    expect(failures).toEqual([]);
  } finally { await browser?.close(); server?.stop(true); await rm(root, { recursive: true, force: true }); }
}, 30_000);
