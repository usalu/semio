import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium, devices, firefox, webkit, type Response } from "playwright";
import forest from "./🔣️forest-mesh-delivery.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const browserChannel = process.argv[3];
const isFirefox = browserChannel === "firefox";
const isWebKit = browserChannel === "webkit";
const selectedEditor = process.env.SEMIO_PAGES_SMOKE_EDITOR;
const forestExample = forest.example;
const forestMesh = forest.identity;

const editors = [
  { route: "block2d", label: /^Block 2D/, surfaces: ["window:block2d-board"] },
  { route: "block3d", label: /^Block 3D/, surfaces: ["window:block3d-world"], world: "window:block3d-world" },
  { route: "block5d", label: /^Block 5D/, surfaces: ["window:block5d-board", "window:block5d-world"], world: "window:block5d-world", phoneTabs: ["Grundriss", "Welt"] },
];
const environments = [
  { name: "desktop", locale: "en-US", viewport: { width: 1440, height: 900 } },
  { name: "phone", locale: "de-DE", viewport: { width: 390, height: 844 }, userAgent: isWebKit ? devices["iPhone 13"].userAgent : isFirefox ? undefined : devices["Pixel 7"].userAgent, isMobile: !isFirefox, hasTouch: true },
];

/** 🔍️ Read the projected camera's relative magnification from the public surface DOM. */
function worldMagnification({ element, camera, min = 0, max = Infinity }: { element?: Element; camera?: string; min?: number; max?: number }): number | false {
  const raw = camera ?? element?.getAttribute("data-viewport-camera-json");
  if (!raw) return false;
  const { position, target, zoom } = JSON.parse(raw) as { position: number[]; target: number[]; zoom: number };
  const magnification = zoom / Math.hypot(...position.map((coordinate, index) => coordinate - target[index]!));
  return magnification > min && magnification < max ? magnification : false;
}

const browser = isFirefox ? await firefox.launch() : isWebKit ? await webkit.launch() : await chromium.launch({ channel: browserChannel });
try {
  assert.ok(selectedEditor === undefined || editors.some(editor => editor.route === selectedEditor));
  for (const { name, ...options } of environments) {
    const context = await browser.newContext(options);
    try {
      for (const editor of editors) {
        if (selectedEditor !== undefined && editor.route !== selectedEditor) continue;
        const page = await context.newPage();
        const errors: string[] = [];
        const diagnostics: object[] = [];
        const failureDetails: object[] = [];
        let phase = "landing";
        const record = (event: object) => {
          diagnostics.push(event);
          if (diagnostics.length > 200) diagnostics.shift();
        };
        const safeUrl = (value: string) => {
          try { const url = new URL(value); return `${url.origin}${url.pathname}`; }
          catch { return "invalid-url"; }
        };
        let meshDelivered = false;
        const forestAssetUrl = new URL(forest.delivery, origin).href;
        const successfulForestAsset = (response: Response) => response.url() === forestAssetUrl && response.ok();
        const observeForestAsset = (response: Response) => {
          if (successfulForestAsset(response)) meshDelivered = true;
        };
        context.on("response", observeForestAsset);
        const isRuntimeAsset = (value: string) => {
          const url = new URL(value);
          return url.origin === origin.origin && /\.wasm(?:\.gz\.bin)?$|\.m?js$|\.glb$/u.test(url.pathname);
        };
        page.on("pageerror", error => {
          const detail = { type: "page-error", phase, error: error.message, stack: error.stack?.slice(0, 1800) };
          record(detail);
          if (failureDetails.length < 50) failureDetails.push(detail);
          errors.push(error.message);
        });
        page.on("console", message => {
          if (["error", "warning"].includes(message.type())) record({ type: "console", level: message.type(), text: message.text().slice(0, 1000), location: safeUrl(message.location().url) });
        });
        page.on("worker", worker => {
          record({ type: "worker-created", url: safeUrl(worker.url()) });
          worker.on("close", () => record({ type: "worker-closed", url: safeUrl(worker.url()) }));
        });
        page.on("request", request => {
          const url = new URL(request.url());
          if ((url.protocol === "http:" || url.protocol === "https:") && url.origin !== origin.origin) {
            errors.push(`Unexpected off-site request ${url.origin}${url.pathname}`);
          }
        });
        page.on("response", response => {
          if (response.status() >= 400) record({ type: "response", status: response.status(), url: safeUrl(response.url()) });
          if (response.status() >= 400 && isRuntimeAsset(response.url())) {
            errors.push(`${response.status()} ${new URL(response.url()).pathname}`);
          }
        });
        page.on("requestfailed", request => {
          const failure = request.failure()?.errorText;
          const detail = { type: "request-failed", error: failure, url: safeUrl(request.url()), method: request.method(), resource: request.resourceType() };
          record(detail);
          if (failureDetails.length < 50) failureDetails.push(detail);
          if (isRuntimeAsset(request.url()) && failure !== "net::ERR_ABORTED") {
            errors.push(`${failure} ${new URL(request.url()).pathname}`);
          }
        });
        try {
          const landing = await page.goto(origin.href);
          assert.ok(landing?.ok());
          assert.equal(await page.locator("html").getAttribute("lang"), options.locale.split("-")[0]);
          const link = page.getByRole("link", { name: editor.label });
          assert.ok(await link.locator("img").evaluate(async image => {
            if (!(image instanceof HTMLImageElement)) return false;
            await image.decode();
            return image.naturalWidth > 0 && image.naturalHeight > 0;
          }));
          const started = Date.now();
          if (options.hasTouch) await link.tap();
          else {
            await link.focus();
            await page.keyboard.press("Enter");
          }
          await page.waitForURL(new URL(`/${editor.route}/`, origin).href);
          const waitForCanvases = async (ids: readonly string[]) => {
            const status = await page.waitForFunction(surfaceIds => {
              const visible = (element: Element) => {
                const rect = element.getBoundingClientRect();
                return rect.width > 0 && rect.height > 0 && getComputedStyle(element).visibility === "visible";
              };
              const failure = Array.from(document.querySelectorAll("[data-shell-fault-boundary][role=alert]")).find(visible);
              if (failure) return { boundary: failure.getAttribute("data-shell-fault-boundary"), detail: failure.textContent?.trim().slice(0, 1000) };
              const mounted = surfaceIds.every(id => Array.from(
                document.querySelectorAll(`[data-surface-id="${CSS.escape(id)}"] canvas`),
              ).some(visible));
              return mounted ? { boundary: null } : null;
            }, ids, { timeout: 45_000 });
            const outcome = await status.jsonValue();
            assert.ok(outcome?.boundary === null, `Renderer boundary ${outcome?.boundary} in ${editor.route} (${ids.join(", ")}): ${outcome?.detail}`);
          };
          const waitForEditor = async () => {
            const status = await page.waitForFunction(() => {
              const failure = document.querySelector("[data-site-startup-failure]:not([hidden])");
              if (failure) return { ready: false, detail: failure.textContent?.trim().slice(0, 1000) };
              const error = document.documentElement.getAttribute("data-semio-os-error");
              if (error !== null) return { ready: false, detail: document.documentElement.getAttribute("data-semio-os-error-detail") ?? error };
              return document.querySelector("[data-semio-os-ready]") ? { ready: true } : null;
            }, null, { timeout: 45_000 });
            const outcome = await status.jsonValue();
            assert.ok(outcome?.ready, outcome?.detail || `${editor.route} startup failed`);
            await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
            if (options.hasTouch && editor.phoneTabs) {
              await page.locator('[data-slot="mode"][data-mobile="true"]').first().waitFor({ timeout: 15_000 });
              for (const [index, title] of editor.phoneTabs.entries()) {
                const tab = page.getByRole("tab", { name: title, exact: true });
                await tab.tap();
                await waitForCanvases([editor.surfaces[index]!]);
                assert.equal(await tab.getAttribute("aria-selected"), "true");
              }
              return;
            }
            await waitForCanvases(editor.surfaces);
          };
          const waitForWorldAsset = async () => {
            if (!editor.world) return;
            await page.waitForFunction(url => performance.getEntriesByName(url, "resource").some(entry => (entry as PerformanceResourceTiming).responseEnd > 0), forestAssetUrl, { timeout: 45_000 });
          };
          phase = "open";
          await waitForEditor();
          const openedInMs = Date.now() - started;
          if (!options.hasTouch && editor.route === "block2d") {
            const section = page.locator('[data-tree-window-key="block2d-play-document.handles"]');
            if (!await section.count()) {
              const heading = page.getByText(/^Handles$/i, { exact: true });
              if (!await heading.count()) await page.getByRole("button", { name: /^(Artifact|Document)$/ }).first().click({ timeout: 10_000 });
              if (!await section.count()) await heading.first().click({ timeout: 10_000 });
            }
            const firstHandle = section.getByRole("treeitem").first();
            await firstHandle.waitFor({ timeout: 15_000 });
            assert.match((await firstHandle.textContent()) ?? "", /\bb-l\b/);
          }
          if (!options.hasTouch && editor.world) {
            await page.locator(`[data-surface-id="${editor.world}"][data-meshes-json*=${JSON.stringify(forestMesh)}]:visible`).first().waitFor({ timeout: 15_000 });
            if (editor.route === "block5d") {
              await page.waitForFunction(() => {
                const world = document.querySelector('[data-surface-id="window:block5d-world"]');
                const markers = JSON.parse(world?.getAttribute("data-vortices-json") ?? "[]");
                return markers.some((marker: { interactionId?: string }) => marker.interactionId === "grip:g0");
              }, null, { timeout: 15_000 });
            }
          }
          await waitForWorldAsset();
          if (!options.hasTouch && editor.world) {
            const selector = `[data-surface-id="${editor.world}"]`;
            const world = await page.locator(`${selector}:visible`).first().elementHandle();
            await world.focus();
            const cameraState = () => world.evaluate(element => ({
              focus: document.activeElement?.outerHTML.split(">")[0].slice(0, 400),
              camera: element.getAttribute("data-viewport-camera-json"),
            }));
            record({ type: "world-before-stability", ...await cameraState() });
            const framed = await (await page.waitForFunction(element => {
              const camera = element.getAttribute("data-viewport-camera-json");
              if (!camera) return false;
              const observed = element as Element & { semioSmokeCamera?: { value: string; since: number } };
              const now = performance.now();
              if (observed.semioSmokeCamera?.value !== camera) {
                observed.semioSmokeCamera = { value: camera, since: now };
                return false;
              }
              if (now - observed.semioSmokeCamera.since < 240) return false;
              delete observed.semioSmokeCamera;
              return camera;
            }, world, { timeout: 8000 })).jsonValue();
            assert.ok(framed, editor.route);
            const initial = worldMagnification({ camera: framed });
            assert.ok(initial, editor.route);
            record({ type: "world-before-zoom-in", initial, ...await cameraState() });
            await world.press("Equal");
            record({ type: "world-zoom-in-key-sent", ...await cameraState() });
            const zoomedIn = await (await page.waitForFunction(worldMagnification, { element: world, min: initial * 1.01 }, { timeout: 8000 })).jsonValue();
            assert.ok(zoomedIn, editor.route);
            record({ type: "world-before-zoom-out", zoomedIn, ...await cameraState() });
            await world.press("Minus");
            record({ type: "world-zoom-out-key-sent", ...await cameraState() });
            await page.waitForFunction(worldMagnification, { element: world, max: zoomedIn * 0.99 }, { timeout: 8000 });
          }
          phase = "back";
          await page.goBack();
          await link.waitFor();
          phase = "forward";
          await page.goForward();
          await waitForEditor();
          await waitForWorldAsset();
          phase = "reload";
          await page.reload();
          await waitForEditor();
          await waitForWorldAsset();
          if (!options.hasTouch && editor.world) {
            phase = "explicit example";
            const example = new URL(`/${editor.route}/`, origin);
            example.searchParams.set("example", forestExample);
            const [opened] = await Promise.all([
              page.goto(example.href),
              meshDelivered || context.waitForEvent("response", { predicate: successfulForestAsset, timeout: 45_000 }),
            ]);
            assert.ok(opened?.ok());
            await waitForEditor();
            await waitForWorldAsset();
            await page.locator(`[data-surface-id="${editor.world}"][data-meshes-json*=${JSON.stringify(forestMesh)}]:visible`)
              .first().waitFor({ timeout: 15_000 });
          }
          assert.deepEqual(errors, [], `${editor.route} on ${name}`);
          console.log(`${editor.route} mounted in ${openedInMs} ms on ${name} and reloaded`);
        } catch (error) {
          const directory = process.env.SEMIO_BROWSER_DIAGNOSTICS;
          if (directory) {
            try {
              await mkdir(directory, { recursive: true });
              const prefix = `${name}-${editor.route}`;
              await page.screenshot({ path: join(directory, `${prefix}.png`), timeout: 5000 }).catch(() => {});
              const rendered = await page.evaluate(() => ({
                ready: document.documentElement.getAttribute("data-semio-os-ready"),
                opening: document.querySelector("[data-semio-document-switch]")?.textContent?.trim().slice(0, 500) ?? null,
                surfaces: [...document.querySelectorAll("[data-surface-id]")].slice(0, 40).map(element => ({
                  id: element.getAttribute("data-surface-id"),
                  width: Math.round(element.getBoundingClientRect().width),
                  height: Math.round(element.getBoundingClientRect().height),
                  canvases: element.querySelectorAll("canvas").length,
                })),
                canvases: document.querySelectorAll("canvas").length,
                panels: [...document.querySelectorAll("[role=tabpanel]")].slice(0, 30).map(element => element.getAttribute("aria-label")),
              })).catch(() => undefined);
              await writeFile(join(directory, `${prefix}.json`), JSON.stringify({ editor: editor.route, environment: name, url: safeUrl(page.url()), errors, failureDetails, diagnostics, rendered }, null, 2));
              console.error(`Browser failure evidence: ${directory}`);
            } catch (diagnosticError) { console.error(`Could not save browser failure evidence: ${diagnosticError}`); }
          }
          console.error(JSON.stringify({ editor: editor.route, environment: name, url: safeUrl(page.url()), errors }));
          throw error;
        } finally {
          context.off("response", observeForestAsset);
          await page.close();
        }
      }
    } finally {
      await context.close();
    }
  }
} finally {
  await browser.close();
}
