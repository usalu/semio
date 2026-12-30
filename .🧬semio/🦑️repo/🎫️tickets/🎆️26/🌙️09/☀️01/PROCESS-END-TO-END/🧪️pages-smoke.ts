import { assertDeferredUnused, catalogDelta } from "./pages-observation.ts";
import { verifyOfflineCatalogReopen } from "./pages-offline-reopen.ts";
import { acceptsDiagnostic } from "./pages-diagnostics.ts";
import type { Page, Request } from "playwright";
import { verifySawTouchPlacement } from "./pages-touch-acceptance.ts";
import { keepDrillEditForWorkshopRetry, verifyDrillSizeEdit, verifySawCutHistory, verifySawPlacementPreview, verifyWorkshopInspection, verifyWorkpiece } from "./pages-editor-acceptance.ts";
import assert from "node:assert/strict";
import { realpath } from "node:fs/promises";
import { resolve, sep } from "node:path";
import { ensureRepositoryBrowserPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";

/** 🧪️ Exercises the Process shell in Chromium against a local site or immutable prepared files. */
export async function runProcessPagesSmoke(input: string, environment = process.env, signal?: AbortSignal, deferredPaths = new Set<string>(), failurePart?: string): Promise<void> {
  assert.ok(input, "Pass a Process release directory or its local development URL");
  signal?.throwIfAborted();
  ensureRepositoryBrowserPathV1(process.cwd(), process.env);
  const { chromium } = await import("playwright");
  const keyboard = environment.PROCESS_SMOKE_KEYBOARD === "1";
  const inspect = environment.PROCESS_SMOKE_INSPECT === "1";
  const bootOnly = environment.PROCESS_SMOKE_BOOT_ONLY === "1";
  const verifyProduct = environment.PROCESS_SMOKE_PRODUCT === "1";
  const traceRetirement = environment.PROCESS_SMOKE_TRACE_RETIREMENT === "1";
  const verifyExtensions = environment.PROCESS_SMOKE_VERIFY_EXTENSIONS === "1";
  const inspectWorkshop = environment.PROCESS_SMOKE_WORKSHOP === "1";
  const touchPlacement = environment.PROCESS_SMOKE_TOUCH_PLACEMENT === "1";
  const installWorkshop = environment.PROCESS_SMOKE_WORKSHOP_INSTALL === "1";
  const selectedLocale = environment.PROCESS_SMOKE_LOCALE;
  assert.ok(!selectedLocale || selectedLocale === "en-US" || selectedLocale === "de-DE", "Use en-US or de-DE for an isolated desktop check");
  const extensionProgress = /Loading extension content|Inhalte der Erweiterungen werden geladen/iu;
  const extensionFailure = /Loading extension content failed|Erweiterungsinhalte konnten nicht|Laden der Erweiterungsinhalte.{0,30}fehlgeschlagen|Inhalte der Erweiterungen.{0,32}fehlgeschlagen/iu;
  const languages = [
    { locale: "en-US", example: "Example", workpiece: "Workpiece", viewer: "Viewer", opening: /Opening example Demo/u, mobile: false },
    { locale: "de-DE", example: "Beispiel", workpiece: "Werkstück", viewer: "Betrachter", opening: /Beispiel Demo wird geöffnet/u, mobile: false },
    { locale: "en-US", example: "Example", workpiece: "Workpiece", viewer: "Viewer", opening: /Opening example Demo/u, mobile: true },
  ];
  const requestedDeferred = new Set<string>();
  let rejectPart = false, rejected = 0, recovered = 0;
  async function serveDirectory(directory: string) {
    const root = await realpath(directory);
    assert.ok(await Bun.file(resolve(root, "index.html")).exists(), "Missing release index.html");
    return Bun.serve({
      hostname: "127.0.0.1",
      port: 0,
      async fetch(request) {
        const url = new URL(request.url);
        if (deferredPaths.has(url.pathname)) requestedDeferred.add(url.pathname);
        if (url.pathname === failurePart && rejectPart) { rejected++; return new Response(null, { status: 503, headers: { "x-process-smoke-injected": "workshop-part" } }); }
        const path = resolve(root, "." + decodeURIComponent(url.pathname === "/" ? "/index.html" : url.pathname));
        if (!path.startsWith(root + sep)) return new Response(null, { status: 404 });
        const physical = await realpath(path).catch(() => undefined);
        if (!physical?.startsWith(root + sep)) return new Response(null, { status: 404 });
        const file = Bun.file(physical);
        if (!await file.exists()) return new Response(null, { status: 404 });
        if (url.pathname === failurePart) recovered++;
        return new Response(file);
      },
    });
  }

  const server = input.startsWith("http://") || input.startsWith("https://") ? undefined : await serveDirectory(input);
  const target = server?.url ?? new URL(input);
  assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(target.hostname), "Use a local Process server");

  function collectErrors(page: Page, expectedPart?: string) {
    const errors: string[] = [];
    const cancellations = new WeakSet<Request>();
    page.on("pageerror", error => errors.push(error.message));
    page.on("requestfailed", request => {
      const reason = request.failure()?.errorText ?? "unknown";
      if (!acceptsDiagnostic({ kind: "failure", url: request.url(), reason, expectedCancellation: cancellations.has(request) }, target.origin))
        errors.push(`Request failed ${reason} ${request.url()}`);
    });
    page.on("response", response => {
      if (!acceptsDiagnostic({ kind: "response", url: response.url(), status: response.status(), injected: response.headers()["x-process-smoke-injected"] === "workshop-part" }, target.origin, expectedPart))
        errors.push(`HTTP ${response.status()} ${response.url()}`);
    });
    return { errors, expectCancellation: (request: Request) => cancellations.add(request) };
  }

  try {
    const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
    const abortBrowser = () => { void browser.close().catch(() => undefined); };
    signal?.addEventListener("abort", abortBrowser, { once: true });
    if (signal?.aborted) abortBrowser();
    const failures: string[] = [];
    try {
      for (const { locale, example, workpiece, viewer, opening, mobile } of languages) {
        if (selectedLocale && (locale !== selectedLocale || mobile)) continue;
        const context = await browser.newContext(mobile
          ? { locale, viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true }
          : verifyProduct ? { locale, viewport: { width: 1600, height: 1000 } } : { locale });
        try {
          const page = await context.newPage();
          if (traceRetirement) await page.route("**/a/D6fpBrTm.js", async route => {
            const response = await route.fetch();
            const source = await response.text();
            const start = source.indexOf("retireInstanceLifecycle:async(g,b,y)=>{");
            const end = source.indexOf("semio.instance.lifecycle.retired", start);
            assert.ok(start >= 0 && end > start, "Prototype lifecycle diagnostic target changed");
            let part = source.slice(start, end);
            const marker = "retireInstanceLifecycle:async(g,b,y)=>{";
            part = part.replace(marker, marker + "console.warn(\"retirement-probe-enter\");const diagSubmit=async(...a)=>{console.warn(\"retirement-probe\",a[1].kind,a[1].receipt?.kind);try{return await Gm(...a)}catch(e){console.warn(\"retirement-probe-fault\",a[1].kind,a[1].receipt?.kind);throw e}};");
            assert.equal(part.split("Gm(b,").length - 1, 5, "Prototype lifecycle turn count changed");
            part = part.replaceAll("Gm(b,", "diagSubmit(b,");
            let rewritten = source.slice(0, start) + part + source.slice(end);
            const destroy = "await ut.handle.destroyApp(ut.session.instanceId)";
            assert.equal(rewritten.split(destroy).length - 1, 1, "Prototype retirement call changed");
            rewritten = rewritten.replace(destroy, "(console.warn(\"retirement-probe-before-destroy\"),await ut.handle.destroyApp(ut.session.instanceId),console.warn(\"retirement-probe-after-destroy\"))");
            console.log("retirement-probe-route-applied");
            await route.fulfill({ response, body: rewritten });
          });
          await page.addInitScript(product => {
            performance.setResourceTimingBufferSize(2048);
            if (product) localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS_INSTANCE_RETIREMENT", "1");
          }, verifyProduct);
          const retirementCount = () => page.evaluate(() => performance.getEntriesByName("semio.session.predecessor.retiring", "mark").length);
          const awaitRetirement = async (before: number) => {
            await page.waitForFunction((previous) => {
              const started = performance.getEntriesByName("semio.session.predecessor.retiring", "mark").slice(previous) as PerformanceMark[];
              if (started.length !== 1) return false;
              const mark = started[0]!, identity = mark.detail as { pluginId?: string; instanceId?: number } | null;
              return typeof identity?.pluginId === "string" && typeof identity.instanceId === "number" &&
                (performance.getEntriesByName("semio.instance.lifecycle.retired", "mark") as PerformanceMark[]).some(done =>
                  done.startTime >= mark.startTime && done.detail?.pluginId === identity.pluginId && done.detail?.instanceId === identity.instanceId);
            }, before, { timeout: 30_000 });
          };
          page.setDefaultTimeout(10_000);
          const { errors } = collectErrors(page);
          requestedDeferred.clear();
          let deferredRequestCount = 0, demanded = false;
          context.on("request", request => {
            const url = new URL(request.url());
            if (url.origin === target.origin && deferredPaths.has(url.pathname)) { requestedDeferred.add(url.pathname); deferredRequestCount++; }
          });
          const beforeDemand = () => { if (!demanded) { assertDeferredUnused(requestedDeferred); demanded = true; } };
          const catalogSnapshot = async () => ({
            requests: deferredRequestCount,
            transferBytes: await page.evaluate(paths => performance.getEntriesByType("resource")
              .filter(entry => { const url = new URL(entry.name); return url.origin === location.origin && paths.includes(url.pathname); })
              .reduce((sum, entry) => sum + (entry as PerformanceResourceTiming).transferSize, 0), [...deferredPaths]),
            time: performance.now(),
          });
          if (keyboard) page.on("console", event => {
            if (event.text().startsWith("process-smoke ")) errors.push(event.text());
          });
          if (verifyProduct) page.on("console", event => {
            if (["error", "warning"].includes(event.type()) &&
                /retirement failed|wasm trap: out of bounds memory access/i.test(event.text())) {
              errors.push(event.text().split("\n", 1)[0]!);
            }
          });
          if (inspect) {
            page.on("console", event => {
              if (["warning", "error"].includes(event.type())) console.log(JSON.stringify({ locale, console: event.text().slice(0, 1000) }));
            });
            page.on("requestfailed", request => {
              if (request.url().startsWith(target.origin + "/")) {
                console.log(JSON.stringify({ locale, failedRequest: request.url(), reason: request.failure()?.errorText }));
              }
            });
          }
          const started = performance.now();
          try {
            await page.goto(target.href, { waitUntil: "domcontentloaded" });
            await page.waitForFunction(
              () => document.documentElement.matches("[data-semio-os-ready], [data-semio-os-error]"),
              null,
              { timeout: 60_000 },
            );
            const shell = await page.evaluate(() => ({
              variant: document.documentElement.getAttribute("data-semio-os-ready"),
              error: document.documentElement.getAttribute("data-semio-os-error"),
              failure: document.documentElement.hasAttribute("data-semio-os-error")
                ? (document.querySelector<HTMLElement>("#root")?.innerText.trim().slice(0, 1200) ?? "")
                : null,
              language: document.documentElement.lang,
              controls: document.querySelectorAll("#root button").length,
            }));
            assert.equal(shell.variant, "process3d", JSON.stringify(shell));
            assert.equal(shell.error, null);
            assert.equal(shell.language.split("-")[0], locale.split("-")[0]);
            assert.ok(shell.controls > 0, "Process did not expose any controls");
            const readyMs = Math.round(performance.now() - started);
            if (!mobile) await page.getByRole("combobox", { name: example, exact: true }).waitFor();
            await page.getByRole("tabpanel", { name: workpiece, exact: true }).waitFor();
            await page.getByText(opening).first().waitFor({ state: "hidden", timeout: 60_000 });
            const loadedMs = Math.round(performance.now() - started);
            const resources = await page.evaluate(() => {
              const local = performance.getEntriesByType("resource")
                .filter(entry => new URL(entry.name).origin === location.origin) as PerformanceResourceTiming[];
              return { localRequests: local.length, transferBytes: local.reduce((sum, entry) => sum + entry.transferSize, 0) };
            });
            console.log(JSON.stringify({ locale, mobile, readyMs, loadedMs, ...resources, ...shell }));
            assertDeferredUnused(requestedDeferred);
            if (keyboard) await page.evaluate(() => {
              for (const name of ["focusin", "keydown", "keyup", "click"]) {
                document.addEventListener(name, event => {
                  const target = event.target instanceof Element ? event.target : null;
                  queueMicrotask(() => console.debug("process-smoke " + JSON.stringify({
                    name,
                    target: target?.tagName,
                    label: target?.getAttribute("aria-label") ?? target?.textContent?.trim().slice(0, 40),
                    prevented: event.defaultPrevented,
                  })));
                }, true);
              }
            });
            if (verifyProduct) await verifyWorkpiece(page, "process-workpiece");
            if (verifyProduct && !mobile && locale === "en-US") await verifyDrillSizeEdit(page, environment.PROCESS_SMOKE_ARCHIVE === "1");
            if (!mobile && !bootOnly) {
              const enabled = page.locator(":enabled");
              const beforeViewer = verifyProduct ? await retirementCount() : 0;
              const viewerButton = page.getByRole("button", { name: viewer, exact: true }).and(enabled);
              if (keyboard) await viewerButton.press("Enter");
              else await viewerButton.click();
              await page.getByRole("button", { name: viewer, exact: true, pressed: true }).waitFor();
              await page.getByRole("tabpanel", { name: workpiece, exact: true }).waitFor();
              if (verifyProduct) {
                await verifyWorkpiece(page, "process-workpiece-view");
                assert.equal(await page.getByRole("spinbutton").count(), 0, "Viewer exposes editable controls");
                await awaitRetirement(beforeViewer);
              }
              const beforeEditor = verifyProduct ? await retirementCount() : 0;
              const editorButton = page.getByRole("button", { name: "Editor", exact: true }).and(enabled);
              if (keyboard) await editorButton.press("Enter");
              else await editorButton.click();
              await page.getByRole("button", { name: "Editor", exact: true, pressed: true }).waitFor();
              if (verifyProduct) { await verifyWorkpiece(page, "process-workpiece"); await awaitRetirement(beforeEditor); }
            }
            if (inspect || verifyExtensions) {
              await page.getByRole("progressbar", { name: extensionProgress }).first().waitFor({ state: "hidden", timeout: 30_000 });
              const extensionError = await page.getByRole("status").filter({ hasText: extensionFailure }).allTextContents();
              if (verifyExtensions) assert.deepEqual(extensionError, []);
              if (extensionError.length > 0) console.log(JSON.stringify({ locale, extensionError }));
            }
            if (inspectWorkshop && !mobile && locale === "en-US") {
              beforeDemand();
              const previewPaintPixels = await verifySawPlacementPreview(page);
              console.log(JSON.stringify({ locale, sawPlacementPreview: true, previewPaintPixels }));
              await verifySawCutHistory(page);
              console.log(JSON.stringify({ locale, sawCutHistory: true }));
            }
            if (inspectWorkshop && mobile) {
              beforeDemand();
              await page.getByRole("button", { name: "Panel", exact: true }).tap();
              await page.getByRole("button", { name: "Panel", exact: true, pressed: true }).waitFor();
              await page.getByRole("button", { name: "Workshop", exact: true }).tap();
              await page.getByRole("button", { name: "Workshop", exact: true, pressed: true }).waitFor();
              await page.getByRole("treeitem", { name: "Generic Saw", exact: true }).waitFor();
              await page.getByRole("application", { name: workpiece, exact: true }).waitFor();
              console.log(JSON.stringify({ locale, mobile, workshopTouch: true }));
            }
            if (touchPlacement && mobile) {
              beforeDemand();
              await verifySawTouchPlacement(page);
              console.log(JSON.stringify({ locale, mobile, sawTouchPlacement: true }));
            }
            if ((inspectWorkshop || installWorkshop) && !mobile) {
              const workshop = page.getByRole("button", { name: locale === "de-DE" ? "Werkstatt" : "Workshop", exact: true }).and(page.locator('[data-slot="panel-tab-button"]'));
              beforeDemand();
              if (await workshop.getAttribute("aria-pressed") !== "true") await workshop.click();
              await page.getByRole("application", { name: workpiece, exact: true }).waitFor();
              if (locale === "en-US") {
                const expected = [
                  ["Concrete", "Diamond Saw"],
                  ["Metal", "Metal Band Saw"],
                  ["Robotic", "6-Axis Robotic Mill"],
                  ["Wood", "Circular Saw"],
                ];
                for (const [material, machine] of expected) {
                  const group = page.getByRole("tree").getByRole("button", { name: material, exact: true });
                  const firstStart = await catalogSnapshot();
                  const alreadyOpen = await group.getAttribute("aria-expanded", { timeout: 30_000 }) === "true";
                  if (!alreadyOpen) await group.click();
                  const catalog = material.toLowerCase(), prefix = "/process3d-workshop.catalog."+catalog+".";
                  const entry = page.getByRole("treeitem", { name: machine, exact: true }).and(page.locator('[id*="'+prefix+'"]'));
                  await entry.waitFor({ timeout: 30_000 });
                  console.log(JSON.stringify({ locale, catalog, phase: alreadyOpen ? "already-open" : "first-open", ...catalogDelta(firstStart, await catalogSnapshot()) }));
                  let installedId: string | undefined, installedTotal: number | undefined;
                  if (installWorkshop) {
                    const id = (await entry.getAttribute("id"))?.split(prefix).at(-1);
                    assert.ok(id && /^[a-zA-Z0-9_-]+$/.test(id), "Workshop catalog entry is missing its machine identity");
                    const windowSelector = '[data-tree-window-key="process3d-play-workshop.machines"]';
                    const installed = page.locator(windowSelector).filter({ visible: true }).first();
                    const total = Number(await installed.getAttribute("data-tree-window-total"));
                    assert.ok(Number.isInteger(total) && total > 0, "Workshop did not report its installed machine count");
                    await entry.locator('[data-slot="tree-label"]').click();
                    await page.waitForFunction(({ windowSelector, expected }) => Array.from(
                      document.querySelectorAll(windowSelector),
                    ).some(window => Number(window.getAttribute("data-tree-window-total")) === expected),
                    { windowSelector, expected: total + 1 }, { timeout: 30_000 });
                    console.log(JSON.stringify({ locale, catalog, installedCount: total + 1 }));
                    await installed.scrollIntoViewIfNeeded();
                    await page.locator('[id$="/machine:'+id+'"]').waitFor({ timeout: 30_000 });
                    console.log(JSON.stringify({ locale, catalog, installed: id }));
                    installedId = id;
                    installedTotal = total + 1;
                  } else {
                    console.log(JSON.stringify({ locale, material, machine }));
                  }
                  await group.click();
                  await group.and(page.locator('[aria-expanded="false"]')).waitFor();
                  const reopenStart = await catalogSnapshot();
                  if (catalog === "concrete" && installedId && installedTotal !== undefined) {
                    await verifyOfflineCatalogReopen(page, group, entry, installedId, installedTotal);
                  } else {
                    await group.click();
                    await entry.waitFor({ timeout: 30_000 });
                  }
                  console.log(JSON.stringify({ locale, catalog, phase: "reopen", offline: catalog === "concrete" && !!installedId, ...catalogDelta(reopenStart, await catalogSnapshot()) }));
                  await group.click();
                  await group.and(page.locator('[aria-expanded="false"]')).waitFor();
                }
                if (inspectWorkshop) {
                  await verifyWorkshopInspection(page);
                  console.log(JSON.stringify({ locale, workshopInspection: true }));
                }
              }
            }
            if (inspect) {
              console.log((await page.locator("#root").ariaSnapshot()).slice(0, 10_000));
              console.log(JSON.stringify(await page.locator("#semio-wgpu-accessibility [data-node-key]").evaluateAll(
                nodes => nodes.slice(0, 80).map(node => ({
                  key: node.getAttribute("data-node-key"),
                  role: node.getAttribute("role"),
                  label: node.getAttribute("aria-label"),
                  title: node.getAttribute("title"),
                  type: node.getAttribute("type"),
                  text: node.textContent?.trim().slice(0, 100),
                })),
              )));
            }
            if (!demanded) assertDeferredUnused(requestedDeferred);
            assert.deepEqual(errors.filter(error => !error.startsWith("process-smoke ")), []);
          } catch (error) {
            if (inspect) console.log((await page.locator("#root").ariaSnapshot().catch(() => "")).slice(0, 12_000));
            const turns = verifyProduct ? await page.evaluate(() => (performance.getEntriesByName("semio.instance.lifecycle.turn", "mark") as PerformanceMark[]).slice(-16).map(entry => entry.detail)).catch(() => []) : [];
          failures.push(`${locale}${mobile ? " mobile" : ""}: ${String(error)}\n${errors.join("\n")}\nretirement turns: ${JSON.stringify(turns)}`);
          }
        } finally {
          await context.close();
        }
      }
      assert.deepEqual(failures, []);
      if (failurePart) {
        assert.ok(server && deferredPaths.has(failurePart), "Failure scenario requires a local staged deferred part");
        const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1000 } });
        const page = await context.newPage();
        const { errors } = collectErrors(page, failurePart);
        requestedDeferred.clear();
        try {
          page.setDefaultTimeout(30_000);
          await page.goto(target.href, { waitUntil: "domcontentloaded" });
          await page.getByRole("tabpanel", { name: "Workpiece", exact: true }).waitFor();
          await page.getByText(/Opening example Demo/u).first().waitFor({ state: "hidden", timeout: 60_000 });
          const preservedDocument = await keepDrillEditForWorkshopRetry(page);
          assertDeferredUnused(requestedDeferred);
          rejected = 0; recovered = 0; rejectPart = true;
          await page.getByRole("button", { name: "Workshop", exact: true }).and(page.locator('[data-slot="panel-tab-button"]')).click();
          const notice = page.locator('[data-semio="packed-load"]');
          const concrete = page.getByRole("tree").getByRole("button", { name: "Concrete", exact: true });
          await Promise.race([concrete.waitFor({ timeout: 60_000 }), notice.getByRole("alert").waitFor({ timeout: 60_000 })]);
          if (!await notice.getByRole("alert").isVisible() && await concrete.getAttribute("aria-expanded") !== "true") await concrete.click();
          await notice.getByRole("alert").waitFor({ timeout: 60_000 });
          assert.ok(rejected > 0, "Concrete part failure was not observed by the server");
          rejectPart = false;
          await notice.getByRole("button", { name: "Try again", exact: true }).click();
          await preservedDocument.assertIdentity();
          const entry = page.getByRole("treeitem", { name: "Diamond Saw", exact: true }).and(page.locator('[id*="/process3d-workshop.catalog.concrete."]'));
          await entry.waitFor({ timeout: 60_000 });
          await preservedDocument.assertIdentity();
          const id = (await entry.getAttribute("id"))?.split("/process3d-workshop.catalog.concrete.").at(-1);
          assert.ok(id && /^[a-zA-Z0-9_-]+$/.test(id));
          const windowSelector = '[data-tree-window-key="process3d-play-workshop.machines"]';
          const installed = page.locator(windowSelector).filter({ visible: true }).first();
          const total = Number(await installed.getAttribute("data-tree-window-total"));
          assert.ok(Number.isInteger(total) && total > 0);
          await entry.locator('[data-slot="tree-label"]').click();
          await page.waitForFunction(({ windowSelector, expected }) => Array.from(document.querySelectorAll(windowSelector)).some(window => Number(window.getAttribute("data-tree-window-total")) === expected), { windowSelector, expected: total + 1 }, { timeout: 30_000 });
          await installed.scrollIntoViewIfNeeded();
          await page.locator('[id$="/machine:' + id + '"]').waitFor();
          assert.ok(recovered > 0, "Concrete part was not fetched successfully after retry");
          await preservedDocument.assertEdit();
          assert.deepEqual(errors, [], "Unexpected browser errors during Workshop retry");
        } catch (error) {
          if (errors.length) throw new AggregateError([error, ...errors.map(message => new Error(message))], "Workshop retry failed with browser diagnostics");
          throw error;
        } finally { rejectPart = false; await context.close(); }
      }
    } finally {
      signal?.removeEventListener("abort", abortBrowser);
      await browser.close();
    }
  } finally {
    await server?.stop(true);
  }
}

if (import.meta.main) {
  const input = process.argv[2];
  assert.ok(input, "Pass a Process release directory or its local development URL");
  await runProcessPagesSmoke(input);
}
