/** 📱️ Production browser journeys at desktop, tablet and phone sizes, including a real match and both 3D courts.
 *
 * The repository test-browser target supplies the release artifact. The repository test-production target tests the canonical public site. An explicit `TEACHING_VOLLEYBALL_URL` tests an already serving site.
 * @see ./🥒️.feature */
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { createServer, type Server } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium, type Browser, type Page } from "playwright";
import { afterAll, beforeAll, expect, it } from "vitest";
import { assertProductionResponse, PRODUCTION_ORIGIN } from "../../🚀️deploy/🎭️production/🟦️.ts";
import { atTestLevel, testLevelBudgetMs } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";

const TYPES: Readonly<Record<string, string>> = { ".css": "text/css", ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm", ".webmanifest": "application/manifest+json", ".xml": "application/xml", ".txt": "text/plain" };
const release = resolve(process.env.TEACHING_VOLLEYBALL_ARTIFACT ?? resolve(import.meta.dirname, "../../📦️packages/🟦️typescript/dist/release"));
const VIEWPORTS = { desktop: { width: 1440, height: 900, touch: false }, phone: { width: 390, height: 844, touch: true }, tablet: { width: 820, height: 1180, touch: true }, landscape: { width: 844, height: 390, touch: true } } as const;
const PAGES = { "#/": "home", "#/simulator": "setup", "#/systems": "systems", "#/techniques": "techniques", "#/rules": "rules", "#/lessons": "lessons", "#/glossary": "glossary", "#/settings": "settings" };
const SESSION = "#/simulator?d=indoor&n=m&r=OH1&s=3&sv=0&v=top&l=2d&log=u....k";

let server: Server | undefined;
let browser: Browser;
let base = process.env.TEACHING_VOLLEYBALL_URL ?? "";

async function serve(root: string): Promise<string> {
  server = createServer(async (request, response) => {
    const pathname = decodeURIComponent(new URL(request.url ?? "/", "http://localhost").pathname);
    const file = resolve(root, "." + (pathname === "/" ? "/index.html" : pathname));
    const content = file.startsWith(root + sep) ? await readFile(file).catch(() => undefined) : undefined;
    response.writeHead(content === undefined ? 404 : 200, { "Content-Type": TYPES[extname(file)] ?? "application/octet-stream" }).end(content);
  });
  await new Promise<void>((ready) => server!.listen(0, "127.0.0.1", ready));
  const address = server.address();
  return `http://127.0.0.1:${typeof address === "object" && address !== null ? address.port : 0}`;
}

beforeAll(async () => {
  if (base === "") {
    if (!existsSync(resolve(release, "index.html"))) {
      throw new Error(`No release site at ${release}. Run the repository test-browser target or set TEACHING_VOLLEYBALL_URL.`);
    }
    base = await serve(release);
  }
  browser = await chromium.launch({ channel: process.env.TEACHING_VOLLEYBALL_BROWSER_CHANNEL ?? "chromium", args: ["--disable-crash-reporter", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
  if (base === PRODUCTION_ORIGIN) {
    const page = await browser.newPage();
    try {
      const response = await page.goto(base, { waitUntil: "domcontentloaded" });
      assertProductionResponse(page.url(), response?.status());
      await page.getByRole("button", { name: "English" }).waitFor({ state: "visible" });
      await page.getByRole("button", { name: "Deutsch" }).waitFor({ state: "visible" });
    } finally {
      await page.close();
    }
  }
}, 60_000);

afterAll(async () => {
  await browser?.close();
  server?.close();
});

const run = (name: string, body: () => Promise<void>): void => atTestLevel(it, "long")(name, body, testLevelBudgetMs("long"));

function browserErrors(page: Page): string[] {
  const errors: string[] = [];
  page.on("console", (message) => { if (message.type() === "error") errors.push(message.text()); });
  page.on("pageerror", (error) => errors.push(String(error)));
  return errors;
}

function simulatorQuery(page: Page): URLSearchParams {
  return new URLSearchParams(new URL(page.url()).hash.split("?")[1]);
}

async function expectNoOverflow(page: Page, description: string): Promise<void> {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(overflow, `${description} scrolls sideways by ${overflow}px`).toBeLessThanOrEqual(1);
}

run("serves the sitemap advertised by the release crawler policy", async () => {
  const page = await browser.newPage();
  try {
    const address = "https://volleyball.semio-tech.com/";
    const robots = await page.request.get(`${base}/robots.txt`);
    expect(robots.ok()).toBe(true);
    const sitemap = (await robots.text()).match(/^Sitemap:\s+(\S+)/mu)?.[1];
    expect(sitemap).toBe(`${address}sitemap.xml`);
    const response = await page.request.get(new URL("/sitemap.xml", base).href);
    expect(response.ok()).toBe(true);
    const xml = await response.text();
    const locations = await page.evaluate((source) => {
      const document = new DOMParser().parseFromString(source, "application/xml");
      return [...document.getElementsByTagNameNS("http://www.sitemaps.org/schemas/sitemap/0.9", "loc")].map((loc) => loc.textContent);
    }, xml);
    expect(locations).toEqual([address]);
    await page.goto(base);
    expect(await page.locator("link[rel=canonical]").getAttribute("href")).toBe(address);
  } finally {
    await page.close();
  }
});

for (const [viewport, size] of Object.entries(VIEWPORTS)) {
  run(`asks for the language and shows every page at ${viewport}`, async () => {
    const context = await browser.newContext({ viewport: { width: size.width, height: size.height }, hasTouch: size.touch, isMobile: size.touch && size.width < 800, colorScheme: "light", locale: "de-CH" });
    try {
      const page = await context.newPage();
      const errors = browserErrors(page);
      await page.goto(`${base}/`);
      await expect.poll(() => page.locator("h1").count()).toBe(1);
      expect(await page.evaluate(() => document.documentElement.hasAttribute("lang"))).toBe(false);
      await page.getByRole("button", { name: "Deutsch" }).click();
      for (const [hash, name] of Object.entries(PAGES)) {
        await page.goto(`${base}/${hash}`);
        await page.locator(`[data-page="${name}"] h1`).waitFor();
        await expectNoOverflow(page, `${viewport} ${hash}`);
        expect(await page.evaluate(() => document.documentElement.lang)).toBe("de");
      }
      await page.goto(`${base}/${SESSION}`);
      await page.locator("[data-volleyball-stage][data-layout='2d'] [data-volleyball-board2d] svg").waitFor();
      await expectNoOverflow(page, `${viewport} simulator session`);
      if (size.touch) {
        const small = await page.evaluate(() => [...document.querySelectorAll<HTMLElement>("button, a[href], [role=radio]")].filter((element) => { const box = element.getBoundingClientRect(); return box.width > 0 && box.height > 0 && (box.height < 43.5 || box.width < 43.5) && getComputedStyle(element).visibility !== "hidden" && !element.closest(".sr-only"); }).map((element) => `${element.tagName} ${(element.getAttribute("aria-label") ?? element.textContent ?? "").trim().slice(0, 30)}`));
        expect(small, `${viewport}: touch targets under 44 px`).toEqual([]);
      }
      expect(errors).toEqual([]);
    } finally {
      await context.close();
    }
  });
}

run("plays and undoes an indoor point, then opens the same match from its URL", async () => {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: "reduce" });
  try {
    await context.addInitScript(() => Object.defineProperty(navigator, "clipboard", { value: { writeText: () => Promise.reject(new Error("Clipboard denied")) } }));
    const page = await context.newPage();
    const errors = browserErrors(page);
    await page.goto(`${base}/#/simulator`);
    await page.getByRole("button", { name: "English" }).click();
    const start = page.getByRole("button", { name: "Start simulation" });
    await expect.poll(() => start.isEnabled()).toBe(false);
    await page.getByRole("radio", { name: /^Women's net/u }).click();
    const startingZone = page.getByRole("button", { name: /^Zone 4:/u });
    await startingZone.click();
    await expect.poll(() => startingZone.getAttribute("aria-pressed")).toBe("true");
    await page.getByText(/^Zone 4: .*from the net/u).waitFor();
    await start.click();
    await expect.poll(() => simulatorQuery(page).get("s")).toBe("4");
    await page.getByRole("radio", { name: "Board", exact: true }).click();
    await page.locator("[data-volleyball-board2d] svg").waitFor();
    const clock = page.getByRole("slider");
    const win = page.getByRole("button", { name: "We win the rally" });
    await expect.poll(() => win.isEnabled()).toBe(false);
    const decisionTime = Number(await clock.getAttribute("max"));
    await clock.press("End");
    await expect.poll(() => win.isEnabled()).toBe(true);
    await win.click();
    await page.getByLabel("Us 1, them 0", { exact: true }).waitFor();
    await expect.poll(async () => Number(await clock.getAttribute("min"))).toBeCloseTo(decisionTime, 2);
    await expect.poll(async () => Number(await clock.inputValue())).toBeCloseTo(decisionTime, 2);
    await page.getByRole("button", { name: "Next contact" }).click();
    expect(Number(await clock.inputValue())).toBeGreaterThan(decisionTime);
    await expect.poll(() => simulatorQuery(page).get("n")).toBe("w");
    await expect.poll(() => simulatorQuery(page).get("log")).toMatch(/^u/u);
    const session = page.url();
    await page.getByRole("button", { name: "Share link" }).click();
    expect(await page.getByRole("textbox", { name: /Copy this link manually/u }).inputValue()).toBe(session);

    await page.getByRole("button", { name: "Undo", exact: true }).click();
    await page.getByLabel("Us 0, them 0", { exact: true }).waitFor();
    await expect.poll(() => simulatorQuery(page).get("log")).toBeNull();

    await page.goto(`${base}/#/simulator?d=beach&n=m&r=P2&s=1&sv=0&v=top&l=2d&log=t....a`);
    await page.getByLabel("Us 0, them 1", { exact: true }).waitFor();
    expect(simulatorQuery(page).get("d")).toBe("beach");
    expect(simulatorQuery(page).get("n")).toBe("m");

    const replay = await browser.newContext({ reducedMotion: "reduce" });
    try {
      const reader = await replay.newPage();
      await reader.goto(session);
      await reader.getByRole("button", { name: "English" }).click();
      await reader.getByLabel("Us 1, them 0", { exact: true }).waitFor();
      await reader.locator("[data-volleyball-board2d] svg").waitFor();
      expect(simulatorQuery(reader).get("n")).toBe("w");
    } finally {
      await replay.close();
    }
    expect(errors).toEqual([]);
  } finally {
    await context.close();
  }
});

run("opens a real serving setup from the rulebook", async () => {
  const context = await browser.newContext({ reducedMotion: "reduce" });
  try {
    const page = await context.newPage();
    const errors = browserErrors(page);
    await page.goto(`${base}/#/rules/indoor`);
    await page.getByRole("button", { name: "English" }).click();
    const serve = page.locator("#rule-serving-team-free").getByRole("link", { name: "Show in simulator" });
    await expect.poll(() => serve.getAttribute("href")).toContain("sv=1");
    expect(await page.locator("#rule-positional-fault").getByRole("link", { name: "Show in simulator" }).count()).toBe(0);
    await serve.click();
    await page.getByRole("button", { name: "Start simulation" }).waitFor();
    expect(simulatorQuery(page).get("sv")).toBe("1");
    expect(errors).toEqual([]);
  } finally {
    await context.close();
  }
});

run("renders the selected technique in the 3D demo", async () => {
  const context = await browser.newContext({ reducedMotion: "reduce" });
  try {
    const page = await context.newPage();
    const errors = browserErrors(page);
    await page.goto(`${base}/#/techniques/serve-underhand`);
    await page.getByRole("button", { name: "English" }).click();
    await page.getByRole("heading", { name: "Underhand Serve", exact: true }).waitFor();
    await page.locator("[data-volleyball-stage3d] canvas[tabindex='0']").waitFor({ timeout: 90_000 });
    await page.getByRole("button", { name: "Replay", exact: true }).click();
    await page.goto(`${base}/#/techniques/block-double-swing`);
    await page.getByRole("heading", { name: "Double Block (Swing)", exact: true }).waitFor();
    await page.locator("[data-volleyball-stage3d] canvas[tabindex='0']").waitFor({ timeout: 90_000 });
    await page.getByRole("button", { name: "Next contact" }).click();
    await expect.poll(() => page.locator("[data-volleyball-caption]").textContent()).toContain("Double Block (Swing): contact");
    expect(errors).toEqual([]);
  } finally {
    await context.close();
  }
});

for (const [discipline, role] of [["indoor", "OH1"], ["beach", "P1"]]) {
  run(`renders the ${discipline} rally in both 3D and on the board`, async () => {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: "reduce" });
    try {
      const page = await context.newPage();
      const errors = browserErrors(page);
      await page.goto(`${base}/#/simulator?d=${discipline}&n=w&r=${role}&s=1&sv=0&v=broadcast&l=split`);
      await page.getByRole("button", { name: "English" }).click();
      await page.locator("[data-volleyball-board2d] svg").waitFor();
      await page.locator("[data-volleyball-stage3d] canvas[tabindex='0']").waitFor({ timeout: 90_000 });
      await page.getByRole("slider").press("End");
      await page.getByRole("radio", { name: /^First person/u }).click();
      await expect.poll(() => simulatorQuery(page).get("v")).toBe("first-person");
      expect(errors).toEqual([]);
    } finally {
      await context.close();
    }
  });
}
