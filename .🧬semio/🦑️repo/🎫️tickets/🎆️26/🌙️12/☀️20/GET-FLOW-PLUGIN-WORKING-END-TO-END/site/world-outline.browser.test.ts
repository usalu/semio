import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import fixture from "../../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🌳️outline/🔣️.json" with { type: "json" };

const worldHost = fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx", import.meta.url));
const canvasHost = fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx", import.meta.url));
const sceneContract = fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🌉️scene-host-contract/🟦️.ts", import.meta.url));

test("the world viewport outline keeps keyboard selection and the context menu on the active node", async () => {
  const generated = join(import.meta.dir, "..", "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "world-outline-")), entry = join(root, "browser.ts");
  let server: ReturnType<typeof Bun.serve> | undefined;
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    await writeFile(entry, `
      import { World3dHost } from ${JSON.stringify(worldHost)};
      import { Canvas2dHost } from ${JSON.stringify(canvasHost)};
      import { WindowInstanceIdContext } from ${JSON.stringify(sceneContract)};
      import { createElement, useState } from "react";
      import { createRoot } from "react-dom/client";
      const fixture = ${JSON.stringify(fixture)};
      const params = new URLSearchParams(location.search);
      const language = params.get("language");
      const paging = params.has("paging");
      const authoredPaging = params.get("paging") === "command";
      window.actions = [];
      window.pageCommands = [];
      window.menus = [];
      window.renderedCanvasLayers = [];
      function Preview() {
        const [rows, setRows] = useState(fixture.rows);
        const [offset, setOffset] = useState(0);
        const [outlinePresent, setOutlinePresent] = useState(true);
        window.setOutlinePresent = setOutlinePresent;
        const controls = language === "de" ? { earlier: "Zurück", later: "Weiter" } : { earlier: "Earlier", later: "Later" };
        const outline = { ...fixture.expected[language], rows: paging ? rows.slice(offset, offset + 1) : rows, domainId: "graph", granularity: "node", total: rows.length, offset,
          before: paging ? rows[offset - 1]?.id ?? null : null, after: paging ? rows[offset + 1]?.id ?? null : null,
          page: { ...(authoredPaging ? { action: "setPreviewOutlinePage" } : { domainId: "preview", granularity: "setting", keep: [] }), anchor: authoredPaging ? "selection-anchor" : "", step: paging ? 1 : rows.length, ...(paging ? controls : {}) } };
        const world3d = { selectionOutlineJson: outlinePresent ? JSON.stringify(outline) : undefined, selectionJson: JSON.stringify({ ids: rows.filter(row => row.selected).map(row => row.id) }), cameraJson: '{"position":[0,0,10],"target":[0,0,0]}' };
        const canvas2d = { layersJson: JSON.stringify([{ role: "meta" }]), selectionOutlineJson: outlinePresent ? JSON.stringify(outline) : undefined };
        window.renderedCanvasLayers.push(canvas2d.layersJson);
        const host = params.get("renderer") === "canvas" ? Canvas2dHost : World3dHost;
        return createElement(WindowInstanceIdContext.Provider, { value: params.get("window") }, createElement(host, {
          node: { surfaceId: "preview", controllerId: "flow", world3d, canvas2d },
          onAction: (request) => {
            if (request.action === "setPreviewOutlinePage") { window.pageCommands.push(request.args); setOffset(request.args.offset); return; }
            if (request.action !== "interactionSelect") return;
            window.actions.push(request.args);
            const [{id}] = JSON.parse(request.args.targets);
            if (request.args.domainId === "preview") { setOffset(Number(id.split(":")[1])); return; }
            const apply = () => setRows((current) => current.map((row) => ({...row, selected: request.args.merge === "replace" ? row.id === id : row.id === id ? !row.selected : row.selected})));
            if (window.deferOutlineSelection) window.applyOutlineSelection = apply;
            else apply();
          },
          onTrigger: () => {},
          requestContextMenu: (request) => { window.menus.push(request); return Promise.resolve([]); },
        }));
      }
      createRoot(document.querySelector("#mount")).render(createElement(Preview));
    `);
    const built = await Bun.build({ entrypoints: [entry], target: "browser", external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"], define: { "process.env.NODE_ENV": JSON.stringify("production"), "import.meta.vitest": "undefined" } });
    expect(built.success).toBe(true);
    const script = await built.outputs[0]!.text();
    server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
      if (new URL(request.url).pathname === "/browser.js") return new Response(script, { headers: { "content-type": "application/javascript" } });
      return new Response(`<!doctype html><html lang="${new URL(request.url).searchParams.get("language") === "de" ? "de" : "en"}"><style>body{margin:0}.h-full{height:100%}.w-full{width:100%}.semio-world-3d-host{height:320px;position:relative}[data-canvas-outline]{position:absolute;z-index:5;left:8px;top:8px}</style><div id="mount" style="width:400px;height:320px"></div><script type="module" src="/browser.js"></script></html>`, { headers: { "content-type": "text/html" } });
    } });
    browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
    for (const language of ["en", "de"] as const) {
      const page = await browser.newPage();
      const failures: string[] = [];
      page.on("pageerror", error => failures.push(error.message));
      await page.goto(new URL(`?language=${language}`, server.url).href);
      const viewport = page.locator("[data-drawing-surface]");
      await page.locator("[data-drawing-surface] canvas").waitFor({ state: "visible", timeout: 5000 });
      const outline = page.getByRole("listbox", { name: fixture.expected[language].label });
      await viewport.focus();
      const originalCamera = await viewport.getAttribute("data-viewport-camera-json");
      await page.keyboard.press("Tab");
      expect(await outline.evaluate(element => element === document.activeElement)).toBe(true);
      await page.keyboard.press("Home");
      await page.keyboard.press("ArrowDown");
      expect(await outline.getAttribute("aria-activedescendant")).toBe(await outline.getByRole("option").nth(1).getAttribute("id"));
      await page.keyboard.press("Space");
      await page.waitForFunction(() => (window as unknown as { actions: unknown[] }).actions.length === 1);
      expect(await viewport.getAttribute("data-viewport-camera-json")).toBe(originalCamera);
      await page.keyboard.press("Home");
      await page.evaluate(() => { Object.assign(window, { deferOutlineSelection: true }); });
      await page.keyboard.press("Shift+F10");
      await page.waitForFunction(() => typeof (window as unknown as { applyOutlineSelection?: () => void }).applyOutlineSelection === "function");
      await page.keyboard.press("Escape");
      await page.evaluate(() => {
        const probe = window as unknown as { deferOutlineSelection: boolean; applyOutlineSelection: () => void };
        probe.deferOutlineSelection = false;
        probe.applyOutlineSelection();
      });
      await page.waitForFunction(() => document.querySelector('[data-canvas-outline] [role="option"]')?.getAttribute("aria-selected") === "true");
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      expect(await page.evaluate(() => (window as unknown as { menus: unknown[] }).menus.length)).toBe(0);
      await outline.focus();
      await page.keyboard.press("Shift+F10");
      const hit = await page.waitForFunction(() => {
        const menus = (window as unknown as { menus: Array<{ surface: { hits: unknown[] } }> }).menus;
        return menus.at(-1)?.surface.hits[0];
      });
      expect(await hit.jsonValue()).toEqual({ domain: "object", id: fixture.rows[0]!.id });
      await outline.focus();
      await page.keyboard.press("End");
      await page.keyboard.press("Shift+F10");
      const selectedHit = await page.waitForFunction(() => {
        const menus = (window as unknown as { menus: Array<{ surface: { hits: unknown[] } }> }).menus;
        return menus[1]?.surface.hits[0];
      });
      expect(await selectedHit.jsonValue()).toEqual({ domain: "object", id: fixture.rows.at(-1)!.id });
      await outline.getByRole("option").nth(1).click();
      expect(await outline.evaluate(element => element === document.activeElement)).toBe(true);
      await page.keyboard.press("Escape");
      expect(await viewport.evaluate(element => element === document.activeElement)).toBe(true);
      if (language === "en") {
        await page.locator("[data-drawing-surface] canvas").evaluate(canvas => {
          const extension = (canvas as HTMLCanvasElement).getContext("webgl2")?.getExtension("WEBGL_lose_context");
          if (!extension) throw new Error("Cannot exercise WebGL context loss");
          Object.assign(window, { restoreWorldContext: () => extension.restoreContext() });
          extension.loseContext();
        });
        const lost = viewport.locator('[role="alert"][data-fault-code="gpu.unavailable"]');
        await lost.waitFor({ timeout: 5000 });
        await outline.focus();
        expect(await outline.evaluate(element => element === document.activeElement)).toBe(true);
        await page.evaluate(() => (window as unknown as { restoreWorldContext(): void }).restoreWorldContext());
        await lost.waitFor({ state: "detached", timeout: 5000 });
        expect(await outline.evaluate(element => element === document.activeElement)).toBe(true);
      }
      expect(failures).toEqual([]);
      await page.close();
    }
    const paged = await browser.newPage();
    await paged.goto(new URL("?language=de&paging=true", server.url).href);
    const pages = paged.getByRole("listbox", { name: fixture.expected.de.label });
    await paged.getByRole("button", { name: fixture.expected.de.label, exact: true }).click({ timeout: 5000 });
    expect(await pages.evaluate(element => element === document.activeElement)).toBe(true);
    const firstOption = await pages.getAttribute("aria-activedescendant");
    const earlier = paged.getByRole("button", { name: "Zurück", exact: true });
    const later = paged.getByRole("button", { name: "Weiter", exact: true });
    expect(await earlier.isDisabled()).toBe(true);
    await later.click();
    await paged.waitForFunction(() => document.querySelector('[data-canvas-outline] [role="option"]')?.getAttribute("aria-posinset") === "2");
    const second = pages.getByRole("option", { selected: true });
    expect(await second.getAttribute("aria-setsize")).toBe("2");
    expect(await pages.getAttribute("aria-activedescendant")).not.toBe(firstOption);
    expect(await later.isDisabled()).toBe(true);
    expect(await pages.evaluate(element => element === document.activeElement)).toBe(true);
    expect(await pages.evaluate(element => element.dispatchEvent(new KeyboardEvent("keydown", { key: "PageDown", bubbles: true, cancelable: true })))).toBe(false);
    await paged.keyboard.press("PageUp");
    await paged.waitForFunction(() => document.querySelector('[data-canvas-outline] [role="option"]')?.getAttribute("aria-posinset") === "1");
    const pageActions = await paged.evaluate(() => (window as unknown as { actions: unknown[] }).actions);
    expect(pageActions).toEqual([1, 0].map(offset => ({ surfaceId: "preview", windowId: "preview", domainId: "preview", targets: JSON.stringify([{ granularity: "setting", id: `outline:${offset}:` }]), merge: "replace", method: "pick" })));
    const showOutline = (present: boolean) => paged.evaluate(value => (window as unknown as { setOutlinePresent: (value: boolean) => void }).setOutlinePresent(value), present);
    await showOutline(false);
    await pages.waitFor({ state: "detached", timeout: 5000 });
    await showOutline(true);
    await paged.getByRole("button", { name: fixture.expected.de.label, exact: true }).waitFor({ timeout: 5000 });
    expect(await pages.evaluate(element => element === document.activeElement)).toBe(false);
    await paged.locator("[data-drawing-surface]").focus();
    await paged.keyboard.press("Tab");
    expect(await pages.evaluate(element => element === document.activeElement)).toBe(true);
    await paged.close();
    for (const renderer of ["world", "canvas"]) {
      const authored = await browser.newPage();
      const windowId = `${renderer}-preview`;
      await authored.goto(new URL(`?language=en&paging=command&renderer=${renderer}&window=${windowId}`, server.url).href);
      await authored.getByRole("button", { name: fixture.expected.en.label, exact: true }).click({ timeout: 5000 });
      await authored.getByRole("button", { name: "Later", exact: true }).click();
      await authored.waitForFunction(() => document.querySelector('[data-canvas-outline] [role="option"]')?.getAttribute("aria-posinset") === "2");
      const authoredRequests = await authored.evaluate(() => {
        const probe = window as unknown as { actions: unknown[]; pageCommands: unknown[] };
        return { graph: probe.actions, pages: probe.pageCommands };
      });
      expect(authoredRequests).toEqual({ graph: [], pages: [{ surfaceId: "preview", windowId, offset: 1, anchor: "selection-anchor" }] });
      if (renderer === "canvas") {
        const layers = await authored.evaluate(() => (window as unknown as { renderedCanvasLayers: string[] }).renderedCanvasLayers);
        expect(layers.length).toBeGreaterThan(1);
        expect(new Set(layers).size).toBe(1);
      }
      await authored.close();
    }
    const withoutWebGl = await browser.newPage();
    await withoutWebGl.addInitScript(() => {
      const getContext = HTMLCanvasElement.prototype.getContext;
      HTMLCanvasElement.prototype.getContext = function (...args: unknown[]) {
        if (!/webgl/i.test(String(args[0])) || document.documentElement.dataset.webglEnabled) return Reflect.apply(getContext, this, args);
        document.documentElement.dataset.webglRefused = "true";
        return null;
      } as typeof getContext;
    });
    await withoutWebGl.goto(new URL("?language=de", server.url).href);
    await withoutWebGl.waitForFunction(() => document.documentElement.dataset.webglRefused === "true", undefined, { timeout: 5000 });
    const notice = withoutWebGl.locator('[role="alert"][data-fault-code="gpu.unavailable"]');
    await notice.waitFor({ timeout: 5000 });
    expect(await notice.textContent()).toContain("Grafik");
    const unavailableOutline = withoutWebGl.getByRole("listbox", { name: fixture.expected.de.label });
    await unavailableOutline.focus({ timeout: 5000 });
    await withoutWebGl.keyboard.press("Home");
    await withoutWebGl.keyboard.press("Space");
    await withoutWebGl.waitForFunction(() => (window as unknown as { actions: unknown[] }).actions.length === 1, undefined, { timeout: 5000 });
    await withoutWebGl.evaluate(() => { document.documentElement.dataset.webglEnabled = "true"; });
    await notice.getByRole("button").press("Enter");
    const recovered = withoutWebGl.locator("[data-drawing-surface]");
    await recovered.locator("canvas").waitFor({ state: "visible", timeout: 5000 });
    expect(await recovered.evaluate(element => element === document.activeElement)).toBe(true);
  } finally {
    await browser?.close();
    await server?.stop(true);
    await rm(root, { force: true, recursive: true });
  }
}, 35_000);
