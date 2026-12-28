/** 🖼️ Standalone overview symbols and lightweight placement metadata.
 * @see ./🥒️.feature */
import { resolve } from "node:path";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { JSDOM } from "jsdom";
import { chromium, webkit } from "playwright";
import { expect, it } from "vitest";
import { overviewStills } from "../../🏗️builder/🌐️vite/🖼️stills/🟦️.ts";

it("keeps compact and wide stills, viewpoint ink and span metadata in standalone sheets", () => {
  const result = overviewStills(resolve(import.meta.dirname, "../../../🗂️catalog"));
  const parse = (xml: string) => new JSDOM(xml, { contentType: "image/svg+xml" }).window.document;
  const full = parse(result.svg), phone = parse(result.phoneSvg);
  expect(full.documentElement.localName).toBe("svg");
  expect(phone.querySelectorAll("symbol").length).toBeGreaterThan(0);
  expect(full.getElementById("staffage-still-hero")).not.toBeNull();
  for (const [name, spans] of Object.entries(result.spans)) {
    expect(full.getElementById(`staffage-still-${name}`)).not.toBeNull();
    for (const span of spans) for (const view of ["elevation", "front", "plan"]) expect(full.getElementById(`staffage-ink-${view}-${span.id}`)).not.toBeNull();
    if (name !== "hero" && !name.endsWith("-wide")) expect(phone.getElementById(`staffage-still-${name}`)).not.toBeNull();
  }
  for (const use of phone.querySelectorAll("use")) expect(phone.getElementById(use.getAttribute("href")!.slice(1))).not.toBeNull();
  expect(phone.querySelector("[id^='staffage-ink-front-'],[id^='staffage-ink-plan-']")).toBeNull();
  expect(phone.querySelector("[stroke='currentColor']")).not.toBeNull();
  expect(result.phoneSvg.length).toBeLessThan(result.svg.length);
  expect(JSON.stringify(result.spans).length).toBeLessThan(result.svg.length / 5);
}, 60000);

it("renders external symbols like inline symbols with inherited currentColor in Chromium and WebKit", async () => {
  const { svg, phoneSvg, spans } = overviewStills(resolve(import.meta.dirname, "../../../🗂️catalog"));
  const category = Object.keys(spans).find((key) => key !== "hero" && !key.endsWith("-wide") && spans[key]!.length > 0)!;
  const html = `<html><body><div style="position:absolute;width:0;height:0;overflow:hidden">${svg}</div><svg id="probe" width="300" height="120" style="color:rgb(200,20,20)"><use href="#staffage-still-${category}"/></svg></body></html>`;
  const server = createServer((request, response) => {
    response.setHeader("Content-Type", request.url?.endsWith(".svg") ? "image/svg+xml" : "text/html");
    response.end(request.url === "/phone.svg" ? phoneSvg : request.url === "/full.svg" ? svg : html);
  });
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
  const address = server.address();
  if (address === null || typeof address === "string") throw new Error("server did not start");
  try {
    for (const browserType of [chromium, webkit]) {
      const browser = await browserType.launch(browserType === chromium ? { channel: "chrome", headless: true } : { headless: true });
      try {
        const page = await browser.newPage({ viewport: { width: 1000, height: 200 }, deviceScaleFactor: 1 });
        await page.goto(`http://127.0.0.1:${address.port}/`);
        const inline = await page.locator("#probe").screenshot();
        const loaded = page.waitForResponse((response) => response.url().endsWith("/phone.svg"));
        await page.locator("#probe use").evaluate((use, id) => use.setAttribute("href", `/phone.svg#staffage-still-${id}`), category);
        await loaded;
        const external = await page.locator("#probe").screenshot();
        await page.locator("#probe use").evaluate((use) => use.removeAttribute("href"));
        const empty = await page.locator("#probe").screenshot();
        const PNG = createRequire(import.meta.url)("pngjs").PNG as { sync: { read(bytes: Buffer): { data: Buffer } } };
        const a = PNG.sync.read(inline).data, b = PNG.sync.read(external).data, blank = PNG.sync.read(empty).data;
        let changed = 0, visible = 0, red = 0;
        for (let i = 0; i < a.length; i += 4) {
          if (a[i] !== b[i] || a[i + 1] !== b[i + 1] || a[i + 2] !== b[i + 2]) changed++;
          if (b[i] !== blank[i] || b[i + 1] !== blank[i + 1] || b[i + 2] !== blank[i + 2]) visible++;
          if (b[i]! > b[i + 1]! + 20) red++;
        }
        expect(changed, `${browserType.name()} different pixels (${visible} visible)`).toBeLessThan(20);
        expect(external.equals(empty), `${browserType.name()} draws visible ink`).toBe(false);
        expect(red, `${browserType.name()} inherits currentColor`).toBeGreaterThan(0);
        const figure = spans[category]![0]!.id;
        const ink = `staffage-ink-plan-${figure}`;
        await page.locator("#probe").evaluate((element) => element.setAttribute("viewBox", "-1 -2 2 2"));
        await page.locator("#probe use").evaluate((use, id) => use.setAttribute("href", `#${id}`), ink);
        const inlineInk = await page.locator("#probe").screenshot();
        const fullLoaded = page.waitForResponse((response) => response.url().endsWith("/full.svg"));
        await page.locator("#probe use").evaluate((use, id) => use.setAttribute("href", `/full.svg#${id}`), ink);
        await fullLoaded;
        const externalInk = await page.locator("#probe").screenshot();
        expect(externalInk.equals(inlineInk), `${browserType.name()} direct plan ink`).toBe(true);
      } finally { await browser.close(); }
    }
  } finally { await new Promise<void>((done, fail) => server.close((error) => error ? fail(error) : done())); }
}, 60000);
