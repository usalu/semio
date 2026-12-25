/** 🔎️ Checks a published graph rewriting site behind a plain static server: `bun check-site.ts <folder>`; `--serve <folder>` only serves it. */
import { lstatSync, mkdirSync, readdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import schema from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };

const serveOnly = process.argv[2] === "--serve";
const folder = resolve(process.argv[serveOnly ? 3 : 2] ?? "");
if (!process.argv[serveOnly ? 3 : 2] || !statSync(folder).isDirectory()) throw new Error("check-site.ts [--serve] <published folder>");
const workspace = join(import.meta.dirname, "../../../../../../../..");
const output = join(import.meta.dirname, "../🗑️generated/site/check");
const bootTimeout = Number(process.env.E2E_BOOT_TIMEOUT_MS ?? 240_000), timeout = Number(process.env.E2E_TIMEOUT_MS ?? 30_000);

const isFile = (path: string): boolean => { try { return statSync(path).isFile(); } catch { return false; } };
const server = Bun.serve({
  port: Number(process.env.SITE_PORT ?? (serveOnly ? 6190 : 0)),
  hostname: "127.0.0.1",
  fetch(request) {
    let path = decodeURIComponent(new URL(request.url).pathname);
    if (path.endsWith("/")) path += "index.html";
    const file = join(folder, path);
    if (file.startsWith(folder) && !path.startsWith("/.git/") && isFile(file)) return new Response(Bun.file(file));
    return new Response(Bun.file(join(folder, "404.html")), { status: 404 });
  },
});
const base = `http://127.0.0.1:${server.port}`;

if (serveOnly) console.log(`serving ${folder} at ${base}/`);
else await check();

function sizes(): { path: string; bytes: number }[] {
  const walk = (at: string): { path: string; bytes: number }[] => readdirSync(join(folder, at), { withFileTypes: true }).flatMap((entry) => {
    const path = at ? `${at}/${entry.name}` : entry.name;
    return path === ".git" ? [] : entry.isDirectory() ? walk(path) : [{ path, bytes: lstatSync(join(folder, path)).size }];
  });
  return walk("").sort((left, right) => right.bytes - left.bytes);
}

async function check(): Promise<void> {
  const NAMES = {
    en: { locale: "en-US", left: "Rule left side", right: "Rule right side", before: "Graph before rewriting", after: "Graph after rewriting", nodes: "Nodes", connections: "Connections", addNode: "Add rule node", other: "Regelknoten hinzufügen" },
    de: { locale: "de-DE", left: "Regel linke Seite", right: "Regel rechte Seite", before: "Graph vor Umschreibung", after: "Graph nach Umschreibung", nodes: "Knoten", connections: "Verbindungen", addNode: "Regelknoten hinzufügen", other: "Add rule node" },
  };
  mkdirSync(output, { recursive: true });
  const failures: string[] = [];
  const expect = (condition: unknown, message: string): void => { if (!condition) { failures.push(message); console.log(`FAIL ${message}`); } };

  const files = sizes(), total = files.reduce((sum, file) => sum + file.bytes, 0), limits = schema["x-semio-host-limits"];
  console.log(`size ${files.length} files, ${total} bytes; largest ${files[0]!.path} ${files[0]!.bytes} bytes`);
  expect(total <= limits.maxTotalBytes, `the site is over ${limits.maxTotalBytes} bytes`);
  expect(files[0]!.bytes <= limits.maxFileBytes, `${files[0]!.path} is over ${limits.maxFileBytes} bytes`);

  const playwright = await loadPlaywrightV1(workspace);
  const browser = await playwright.chromium.launch({ headless: process.env.E2E_HEADED !== "1" });
  try {
    for (const [language, names] of Object.entries(NAMES)) {
      const context = await browser.newContext({ locale: names.locale, viewport: { width: 1600, height: 1000 } });
      const page = await context.newPage();
      page.setDefaultTimeout(timeout);
      const errors: string[] = [], foreign: string[] = [];
      context.on("request", (request: any) => { const url = request.url(); if (!url.startsWith(base + "/") && !/^(data|blob):/u.test(url)) foreign.push(url); });
      context.on("console", (message: any) => { if (message.type() === "error") errors.push(message.text()); });
      page.on("pageerror", (error: Error) => errors.push(error.message));
      const graph = (surface: string): any => page.getByRole("application", { name: surface, exact: true }).getByRole("application", { name: new RegExp(` — \\d+ ${names.nodes}, \\d+ ${names.connections}$`) });
      const nodes = async (surface: string): Promise<number> => Number(/ — (\d+) /u.exec((await graph(surface).getAttribute("aria-label")) ?? "")?.[1]);
      const until = async (surface: string, count: number, message: string): Promise<void> => {
        const deadline = Date.now() + timeout;
        while ((await nodes(surface).catch(() => NaN)) !== count) {
          if (Date.now() > deadline) throw new Error(message);
          await page.waitForTimeout(100);
        }
      };
      const boot = async (): Promise<void> => {
        await page.waitForSelector("[data-semio-os-ready],[data-semio-os-error]", { state: "attached", timeout: bootTimeout });
        const failure = await page.evaluate(() => document.querySelector("[data-semio-os-error]")?.getAttribute("data-semio-os-error"));
        if (failure) throw new Error(`shell boot failed: ${failure}`);
        await graph(names.left).waitFor({ state: "visible", timeout: bootTimeout });
      };
      try {
        await page.goto(`${base}/`, { waitUntil: "domcontentloaded" });
        await boot();
        for (const surface of [names.left, names.right, names.before, names.after]) await graph(surface).waitFor({ state: "visible" });
        await until(names.left, 2, "the opening example is not shown: the left side should have 2 nodes");
        expect((await page.evaluate(() => document.documentElement.lang)) === language, `${language}: the page language is not ${language}`);
        expect((await page.getByRole("button", { name: names.other, exact: true }).count()) === 0, `${language}: shows the other language`);
        await page.getByRole("button", { name: names.addNode, exact: true }).first().click();
        await until(names.left, 3, "the edit did not add a node");
        await page.waitForTimeout(2000);
        await page.reload({ waitUntil: "domcontentloaded" });
        await boot();
        await until(names.left, 3, "the edit was lost on reload");
        await page.screenshot({ path: join(output, `${language}.png`) });
        console.log(`ok   ${language} boots, shows the example, keeps an edit over a reload`);
      } catch (error) {
        expect(false, `${language}: ${(error as Error).message.split("\n")[0]}`);
        await page.screenshot({ path: join(output, `${language}-failed.png`) }).catch(() => undefined);
      }
      expect(errors.length === 0, `${language}: console errors: ${errors.slice(0, 5).join(" | ")}`);
      expect(foreign.length === 0, `${language}: requests left the origin: ${[...new Set(foreign)].slice(0, 5).join(" ")}`);
      await context.close();
    }
  } finally {
    await browser.close();
    server.stop(true);
  }
  console.log(JSON.stringify({ files: files.length, totalBytes: total, largest: files[0], failures }));
  process.exit(failures.length ? 1 : 0);
}
