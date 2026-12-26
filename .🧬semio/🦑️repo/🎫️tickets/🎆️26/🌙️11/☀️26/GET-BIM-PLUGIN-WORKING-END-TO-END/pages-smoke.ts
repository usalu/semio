import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import type { Server } from "node:http";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import type { Browser } from "playwright";
import fixture from "./pages-smoke.json" with { type: "json" };

const [checkout, previous] = process.argv.slice(2);
assert.ok(checkout, "Pass a built Pages folder");
const load = (file: string) => import(pathToFileURL(resolve(file)).href);
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const { repoPlaywrightBrowsersPath } = await load(repo + "/🏃️process/🌿️environment/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
const { browserLaunchOptionsV1, launchBrowserV1 } = await load(repo + "/🧪️testing/🌐️browser/🟦️.ts");
const { serveStaticSite } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { server, origin } = await serveStaticSite(checkout);

const stopSite = async (server: Server): Promise<void> => {
  server.closeAllConnections();
  await new Promise<void>((closed, rejected) => server.close(error => error ? rejected(error) : closed()));
};

async function checkPagesUpgrade(browser: Browser, previous: string, candidate: string): Promise<void> {
  const oldSite = await serveStaticSite(previous);
  let activeServer: Server | undefined = oldSite.server;
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 960 } });
  try {
    const page = await context.newPage();
    const route = new URL("/", oldSite.origin);
    route.searchParams.set("example", fixture.example);
    route.searchParams.set("role", "viewer");
    const viewer = page.locator('button[data-app-id="s.bim.model@1/*#viewer"][aria-pressed="true"]');
    assert.equal((await page.goto(route.href, { waitUntil: "domcontentloaded" }))?.status(), 200);
    await viewer.waitFor({ timeout: 180_000 });
    await page.waitForFunction(() => navigator.serviceWorker.controller !== null, undefined, { timeout: 60_000 });
    await page.evaluate(() => {
      Object.assign(window, { bimPreviousController: navigator.serviceWorker.controller });
    });

    const [oldWorker, newWorker] = await Promise.all([
      readFile(join(previous, "storage-worker.js")),
      readFile(join(candidate, "storage-worker.js")),
    ]);
    await stopSite(oldSite.server);
    activeServer = undefined;
    const updated = await serveStaticSite(candidate, Number(route.port));
    activeServer = updated.server;
    assert.equal(updated.origin, oldSite.origin);
    if (!oldWorker.equals(newWorker)) {
      await page.evaluate(async () => {
        const registration = await navigator.serviceWorker.getRegistration();
        if (!registration) throw new Error("Pages worker registration was lost before update");
        await registration.update();
      });
      await page.waitForFunction(() => {
        const before = (window as Window & { bimPreviousController?: ServiceWorker }).bimPreviousController;
        const controller = navigator.serviceWorker.controller;
        return controller !== null && controller !== before && controller.state === "activated";
      }, undefined, { timeout: 60_000 });
    }

    assert.equal((await page.reload({ waitUntil: "domcontentloaded" }))?.status(), 200);
    const site = JSON.parse((await page.locator('script#semio-site[type="application/json"]').textContent()) ?? "null");
    assert.equal(site?.current, "bim");
    await viewer.waitFor({ timeout: 180_000 });
    const modelWindow = fixture.roles.find(row => row.role === "viewer")?.windows.find(row => row.mesh);
    assert.ok(modelWindow, "A viewer fixture must request a rendered model");
    const suffix = JSON.stringify(modelWindow.id) + "]";
    const drawn = page.locator(`[data-surface-id^="window:"][data-surface-id$='${suffix}'] canvas[data-world-geometry-drawn]`).first();
    await drawn.waitFor({ state: "visible", timeout: 60_000 });
    const missing = await page.request.get(new URL("/missing-bim-acceptance-route/", updated.origin).href);
    assert.equal(missing.status(), 404);
    assert.match(await missing.text(), /id="semio-site-page"/u);
    console.log("The previous Pages profile upgraded at the same origin and drew the BIM model");
  } finally {
    await context.close();
    if (activeServer) await stopSite(activeServer);
  }
}

try {
  const browser: Browser = await launchBrowserV1(browserLaunchOptionsV1());
  try {
    const failures: unknown[] = [];
    for (const { role, windows } of fixture.roles) {
      const start = performance.now();
      const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 960 } });
      const faults: string[] = [];
      const browserMessages: string[] = [];
      const page = await context.newPage();
      try {
        page.on("pageerror", error => faults.push(error.message));
        page.on("console", message => {
          if (message.type() === "error" || message.type() === "warning") {
            browserMessages.push(message.text().slice(0, 300));
            if (browserMessages.length > 12) browserMessages.shift();
          }
        });
        page.on("response", response => {
          if (response.status() >= 400 && new URL(response.url()).origin === origin) faults.push(`HTTP ${response.status()} ${decodeURI(response.url())}`);
        });
        page.setDefaultTimeout(30_000);
        await page.addInitScript(() => performance.setResourceTimingBufferSize(2000));
        const route = new URL("/", origin);
        route.searchParams.set("example", fixture.example);
        if (role === "viewer") route.searchParams.set("role", role);
        assert.equal((await page.goto(route.href, { waitUntil: "domcontentloaded" }))?.status(), 200);
        await page.locator(`button[data-app-id="s.bim.model@1/*#${role}"][aria-pressed="true"]`).waitFor({ timeout: 180_000 });
        console.log(`${role} shell activated after ${Math.round(performance.now() - start)} ms`);
        for (const window of windows) {
          const suffix = JSON.stringify(window.id) + "]";
          const selector = `[data-surface-id^="window:"][data-surface-id$='${suffix}']`;
          const surface = page.locator(selector).first();
          await surface.waitFor({ state: "attached", timeout: 60_000 });
          if (window.canvas || window.mesh) {
            const canvas = surface.locator("canvas").first();
            await canvas.waitFor({ state: "attached", timeout: 60_000 });
            console.log(JSON.stringify({ role, window: window.id, canvas: await canvas.boundingBox() }));
          }
          if (window.mesh) {
            await page.waitForFunction(({ selector, mesh }) => {
              const surface = document.querySelector<HTMLElement>(selector);
              const scene = surface?.matches("[data-meshes-json]") ? surface : surface?.querySelector<HTMLElement>("[data-meshes-json]");
              const canvas = scene?.querySelector<HTMLCanvasElement>("canvas[data-world-geometry-drawn]");
              const drawn = canvas?.dataset.worldGeometryRevision === scene?.dataset.worldGeometryRevision
                && Number(canvas?.dataset.worldGeometryVertices) > 0
                && (canvas?.getBoundingClientRect().width ?? 0) > 0
                && (canvas?.getBoundingClientRect().height ?? 0) > 0;
              const instances = JSON.parse(scene?.getAttribute("data-instances-json") || "[]") as { meshId?: string }[];
              const drawnMesh = canvas?.dataset.worldGeometryMesh;
              return drawn && instances.some(instance => instance.meshId === mesh)
                && instances.some(instance => instance.meshId === drawnMesh);
            }, { selector, mesh: fixture.mesh }, { timeout: 60_000, polling: 500 });
          }
          console.log(`${role} ${window.id}: ready after ${Math.round(performance.now() - start)} ms`);
        }
        const timing = await page.evaluate(() => {
          const local = performance.getEntriesByType("resource").filter((entry): entry is PerformanceResourceTiming =>
            new URL(entry.name).origin === location.origin && "encodedBodySize" in entry,
          );
          return {
            requests: local.length,
            transferBytes: local.reduce((total, entry) => total + entry.transferSize, 0),
            encodedBodyBytes: local.reduce((total, entry) => total + entry.encodedBodySize, 0),
            largest: local.sort((a, b) => b.transferSize - a.transferSize).slice(0, 3).map(entry => ({
              path: decodeURI(new URL(entry.name).pathname),
              transferBytes: entry.transferSize,
              encodedBodyBytes: entry.encodedBodySize,
            })),
          };
        });
        console.log(JSON.stringify({ role, openedMs: Math.round(performance.now() - start), ...timing }));
        if (role === "editor") {
          const name = page.locator('input[data-ui-node-key="bim-properties.name.input"]');
          if (!(await name.isVisible())) {
            const properties = page.getByText("Properties", { exact: true });
            if (!(await properties.isVisible())) await page.getByText("Inspection", { exact: true }).click();
            if (!(await name.isVisible())) await properties.click();
          }
          await name.waitFor();
          assert.equal(await name.inputValue(), fixture.edit.before);
          await name.fill(fixture.edit.after);
          await name.blur();
          await page.waitForFunction(value => {
            const input = document.querySelector<HTMLInputElement>('input[data-ui-node-key="bim-properties.name.input"]');
            return input?.value === value && input.dataset.draftDirty !== "true";
          }, fixture.edit.after);
          console.log("Editor accepted the project name edit");
        }
        assert.deepEqual(faults, []);
      } catch (error) {
        const body = await page.locator("body").innerText({ timeout: 1000 }).catch(() => "");
        const surfaces = await page.locator("[data-surface-id]").evaluateAll(elements => elements.map(element => ({
          id: element.getAttribute("data-surface-id"),
          canvases: element.querySelectorAll("canvas").length,
        }))).catch(() => []);
        const canvasCount = await page.locator("canvas").count().catch(() => 0);
        const geometry = await page.locator("[data-meshes-json]").evaluateAll(elements => elements.map(element => ({
          id: element.getAttribute("data-surface-id"),
          meshBytes: element.getAttribute("data-meshes-json")?.length,
          meshIds: (JSON.parse(element.getAttribute("data-instances-json") || "[]") as { meshId?: string }[]).slice(0, 12).map(instance => instance.meshId),
          revision: element.getAttribute("data-world-geometry-revision"),
          drawn: element.querySelector("canvas")?.getAttribute("data-world-geometry-drawn"),
        }))).catch(() => []);
        console.error(JSON.stringify({ role, faults, browserMessages, surfaces, canvasCount, geometry, body: body.slice(0, 1400), error: String(error) }));
        failures.push(error);
      } finally {
        await context.close();
      }
    }
    if (failures.length) throw new AggregateError(failures, "BIM Pages browser smoke failed");
    if (previous) await checkPagesUpgrade(browser, previous, checkout);
  } finally {
    await browser.close();
  }
} finally {
  await stopSite(server);
}
