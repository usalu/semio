import assert from "node:assert/strict";
import { createReadStream } from "node:fs";
import { stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium, expect } from "@playwright/test";
import { probeInkBoundsV1, probeRectangleEdgesV1 } from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests/🔬️canvas/🟦️.ts";
import drawingFixture from "../../../../../../../✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-mounted-svg/🔣️.json" with { type: "json" };

export async function smoke(directory) {
  assert(directory, "Pass the assembled Procedural trial directory.");
  const root = resolve(directory);
  const mime = new Map([
    [".html", "text/html; charset=utf-8"], [".js", "text/javascript; charset=utf-8"],
    [".mjs", "text/javascript; charset=utf-8"], [".css", "text/css; charset=utf-8"],
    [".json", "application/json; charset=utf-8"], [".wasm", "application/wasm"],
    [".svg", "image/svg+xml"], [".png", "image/png"], [".woff2", "font/woff2"],
  ]);
  const server = createServer(async (request, response) => {
    try {
      const url = new URL(request.url, "http://localhost");
      const path = resolve(root, "." + decodeURIComponent(url.pathname === "/" ? "/index.html" : url.pathname));
      const file = path.startsWith(root + sep) && await stat(path).catch(() => undefined);
      if (!file?.isFile()) return response.writeHead(404).end();
      response.writeHead(200, { "Content-Type": mime.get(extname(path)) ?? "application/octet-stream", "Content-Length": file.size });
      if (request.method === "HEAD") response.end();
      else createReadStream(path).pipe(response);
    } catch {
      response.writeHead(500).end();
    }
  });
  await new Promise((ready, reject) => server.once("error", reject).listen(0, "127.0.0.1", ready));
  const url = `http://127.0.0.1:${server.address().port}`;
  let browser, page;
  const errors = [];
  const surfaces = ["window:generation2d-preview", "generation2d.play.preview", "generation2d.view.preview"];
  try {
    browser = await chromium.launch({ args: ["--enable-unsafe-webgpu", "--enable-unsafe-swiftshader", "--use-angle=swiftshader"] });
    page = await browser.newPage({ locale: "en-US" });
    page.on("pageerror", (error) => errors.push(`pageerror: ${error.message}`));
    page.on("console", (message) => { if (message.type() === "error") errors.push(`console: ${message.text()}`); });
    page.on("requestfailed", (request) => errors.push(`request failed: ${request.url()} ${request.failure()?.errorText}`));
    page.on("response", (response) => { if (response.status() >= 400) errors.push(`HTTP ${response.status()} ${response.url()}`); });
    assert.equal((await page.goto(url)).status(), 200);
    await page.getByRole("link", { name: "Open Procedural 2D" }).click({ timeout: 60_000 });
    const picker = page.locator('[id="playground.navbar.fixture"]');
    for (const name of [/^No Example$/i, /^Demo$/i]) {
      await picker.click({ timeout: 60_000 });
      await page.getByRole("option", { name }).click();
    }
    const width = page.getByRole("slider", { name: "Width", exact: true }).first();
    await width.waitFor({ timeout: 60_000 });
    const value = () => width.evaluate((node) => String(node.getAttribute("aria-valuenow") ?? node.value));
    await expect.poll(value).toBe("30");
    const canvasPage = { probe: (expression) => page.evaluate(expression) };
    const surface = "window:generation2d-preview";
    const observe = async (label, expectedWidth) => {
      const completed = await page.waitForFunction(() => {
        const text = document.body.innerText;
        return !/opening example|computing [0-9]+ of [0-9]+|, computing|, waiting/i.test(text);
      }, undefined, { timeout: 120_000 }).then(() => true).catch(() => false);
      const status = await page.locator("body").innerText();
      const bounds = await probeInkBoundsV1(canvasPage, surface).catch((error) => String(error));
      const edges = await probeRectangleEdgesV1(canvasPage, surface, expectedWidth, drawingFixture.height).catch((error) => String(error));
      const canvases = await page.locator('[data-surface-id="window:generation2d-preview"] canvas').evaluateAll((nodes) => nodes.map((canvas) => {
        const context = canvas.getContext("2d");
        if (!context) return { width: canvas.width, height: canvas.height, error: "No 2D context" };
        const data = context.getImageData(0, 0, canvas.width, canvas.height).data;
        const colors = new Map();
        let transparent = 0, nontransparent = 0, dark = 0;
        for (let i = 0; i < data.length; i += 4) {
          const key = Array.from(data.subarray(i, i + 4)).join(",");
          colors.set(key, (colors.get(key) ?? 0) + 1);
          if (data[i + 3] === 0) transparent++;
          else { nontransparent++; if (data[i] < 160 && data[i + 1] < 160 && data[i + 2] < 160) dark++; }
        }
        return { width: canvas.width, height: canvas.height, clientWidth: canvas.clientWidth, clientHeight: canvas.clientHeight, transparent, nontransparent, dark, colors: [...colors.entries()].sort((a, b) => b[1] - a[1]).slice(0, 10) };
      }));
      const screenshot = resolve(import.meta.dirname, "🗑️generated", "poc-observe-" + label + ".png");
      await page.screenshot({ path: screenshot });
      console.log("Diagnostic observation:", JSON.stringify({ label, expectedWidth, completed, status, bounds, edges, canvases, screenshot }));
    };
    await observe("before", 30);
    await width.press("ArrowRight");
    await expect.poll(value).toBe("31");
    await observe("after", 31);
    assert.deepEqual(errors, [], "Browser runtime and network errors");
    console.log("Diagnostic only: Width control changed from 30 to 31; canvas measurements above do not by themselves establish paint proof.");
  } catch (error) {
    console.error("Browser runtime and network errors:", JSON.stringify(errors));
    if (page) {
      const canvasPage = { probe: (expression) => page.evaluate(expression) };
      const probes = {};
      for (const id of surfaces) {
        probes[id] = {};
        for (const width of [30, 31]) {
          probes[id][width] = await probeRectangleEdgesV1(canvasPage, id, width, drawingFixture.height).catch((error) => String(error));
        }
      }
      const dom = await page.evaluate(() => ({
        status: document.body.innerText.slice(0, 8000),
        surfaces: Array.from(document.querySelectorAll("[data-surface-id]")).map((node) => ({
          id: node.getAttribute("data-surface-id"),
          visible: !!node.getClientRects().length,
          html: node.getAttribute("data-surface-id")?.includes("preview") ? node.outerHTML.slice(0, 4000) : undefined,
          canvases: Array.from(node.querySelectorAll("canvas")).map((canvas) => ({
            width: canvas.width, height: canvas.height, clientWidth: canvas.clientWidth, clientHeight: canvas.clientHeight,
          })),
        })),
      })).catch((error) => String(error));
      console.error("Preview diagnostics:", JSON.stringify({ probes, dom }));
    }
    throw error;
  } finally {
    await browser?.close();
    await new Promise((done) => server.close(done));
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) await smoke(process.argv[2]);
