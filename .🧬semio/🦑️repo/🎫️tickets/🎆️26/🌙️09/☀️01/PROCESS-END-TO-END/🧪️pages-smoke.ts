import assert from "node:assert/strict";
import { realpath } from "node:fs/promises";
import { resolve, sep } from "node:path";
import { ensureRepositoryBrowserPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";

const input = process.argv[2];
assert.ok(input, "Pass a Process release directory or its local development URL");
ensureRepositoryBrowserPathV1(process.cwd(), process.env);
const { chromium } = await import("playwright");
const keyboard = process.env.PROCESS_SMOKE_KEYBOARD === "1";
const inspect = process.env.PROCESS_SMOKE_INSPECT === "1";
const bootOnly = process.env.PROCESS_SMOKE_BOOT_ONLY === "1";
const verifyExtensions = process.env.PROCESS_SMOKE_VERIFY_EXTENSIONS === "1";
const inspectWorkshop = process.env.PROCESS_SMOKE_WORKSHOP === "1";
const selectedLocale = process.env.PROCESS_SMOKE_LOCALE;
assert.ok(!selectedLocale || selectedLocale === "en-US" || selectedLocale === "de-DE", "Use en-US or de-DE for an isolated desktop check");
const extensionProgress = /Loading extension content|Inhalte der Erweiterungen werden geladen/iu;
const extensionFailure = /Loading extension content failed|Erweiterungsinhalte konnten nicht|Laden der Erweiterungsinhalte.{0,30}fehlgeschlagen|Inhalte der Erweiterungen.{0,32}fehlgeschlagen/iu;
const languages = [
  { locale: "en-US", example: "Example", workpiece: "Workpiece", viewer: "Viewer", opening: /Opening example Demo/u, mobile: false },
  { locale: "de-DE", example: "Beispiel", workpiece: "Werkstück", viewer: "Betrachter", opening: /Beispiel Demo wird geöffnet/u, mobile: false },
  { locale: "en-US", example: "Example", workpiece: "Workpiece", viewer: "Viewer", opening: /Opening example Demo/u, mobile: true },
];
async function serveDirectory(directory: string) {
  const root = await realpath(directory);
  assert.ok(await Bun.file(resolve(root, "index.html")).exists(), "Missing release index.html");
  return Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    async fetch(request) {
      const url = new URL(request.url);
      const path = resolve(root, "." + decodeURIComponent(url.pathname === "/" ? "/index.html" : url.pathname));
      if (!path.startsWith(root + sep)) return new Response(null, { status: 404 });
      const physical = await realpath(path).catch(() => undefined);
      if (!physical?.startsWith(root + sep)) return new Response(null, { status: 404 });
      const file = Bun.file(physical);
      return await file.exists()
        ? new Response(file)
        : new Response(null, { status: 404 });
    },
  });
}

const server = input.startsWith("http://") || input.startsWith("https://") ? undefined : await serveDirectory(input);
const target = server?.url ?? new URL(input);
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(target.hostname), "Use a local Process server");

try {
  const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
  const failures: string[] = [];
  try {
    for (const { locale, example, workpiece, viewer, opening, mobile } of languages) {
      if (selectedLocale && (locale !== selectedLocale || mobile)) continue;
      const context = await browser.newContext(mobile
        ? { locale, viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true }
        : { locale });
      try {
        const page = await context.newPage();
        page.setDefaultTimeout(10_000);
        const errors: string[] = [];
        if (keyboard) page.on("console", event => {
          if (event.text().startsWith("process-smoke ")) errors.push(event.text());
        });
        page.on("pageerror", error => errors.push(error.message));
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
        page.on("response", response => {
          if (response.status() >= 400 && response.url().startsWith(target.origin + "/")) {
            errors.push(`HTTP ${response.status()} ${response.url()}`);
          }
        });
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
          if (!mobile && !bootOnly) {
            const enabled = page.locator(":enabled");
            const viewerButton = page.getByRole("button", { name: viewer, exact: true }).and(enabled);
            if (keyboard) await viewerButton.press("Enter");
            else await viewerButton.click();
            await page.getByRole("button", { name: viewer, exact: true, pressed: true }).waitFor();
            await page.getByRole("tabpanel", { name: workpiece, exact: true }).waitFor();
            const editorButton = page.getByRole("button", { name: "Editor", exact: true }).and(enabled);
            if (keyboard) await editorButton.press("Enter");
            else await editorButton.click();
            await page.getByRole("button", { name: "Editor", exact: true, pressed: true }).waitFor();
          }
          if (inspect || verifyExtensions) {
            await page.getByRole("progressbar", { name: extensionProgress }).first().waitFor({ state: "hidden", timeout: 30_000 });
            const extensionError = await page.getByRole("status").filter({ hasText: extensionFailure }).allTextContents();
            if (verifyExtensions) assert.deepEqual(extensionError, []);
            if (extensionError.length > 0) console.log(JSON.stringify({ locale, extensionError }));
          }
          if (inspectWorkshop && !mobile) {
            const workshop = page.getByRole("button", { name: locale === "de-DE" ? "Werkstatt" : "Workshop", exact: true });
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
                if (await group.getAttribute("aria-expanded", { timeout: 30_000 }) !== "true") await group.click();
                await page.getByRole("treeitem", { name: machine, exact: true }).waitFor({ timeout: 30_000 });
                console.log(JSON.stringify({ locale, material, machine }));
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
          assert.deepEqual(errors.filter(error => !error.startsWith("process-smoke ")), []);
          console.log(JSON.stringify({ locale, mobile, readyMs, loadedMs, ...resources, ...shell }));
        } catch (error) {
          failures.push(`${locale}${mobile ? " mobile" : ""}: ${String(error)}\n${errors.join("\n")}`);
        }
      } finally {
        await context.close();
      }
    }
    assert.deepEqual(failures, []);
  } finally {
    await browser.close();
  }
} finally {
  await server?.stop(true);
}
