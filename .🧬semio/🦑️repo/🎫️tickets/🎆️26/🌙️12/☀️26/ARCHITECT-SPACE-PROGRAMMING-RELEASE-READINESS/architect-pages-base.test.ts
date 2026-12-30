import assert from "node:assert/strict";
import { expect, mock, test } from "bun:test";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import { build } from "vite";
import cases from "./architect-pages-base.json";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";

mock.module(import.meta.resolve("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts"), () => ({
  createFrameworkOsDevConfig: () => async () => ({ base: "/" }),
}));
mock.module(import.meta.resolve("../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts"), () => ({
  specificOsDevBuildInventoryV1: () => ({}),
}));

const { default: createConfig } = await import("../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🏛️architect/🏗️builder/🌐️vite/🟦️.ts");
const staticBase = async () => {
  const prior = process.env.SEMIO_STATIC_SITE;
  try {
    let relative: string | undefined;
    for (const row of cases.cases) {
      if (row.staticSite === null) delete process.env.SEMIO_STATIC_SITE;
      else process.env.SEMIO_STATIC_SITE = row.staticSite;
      const command = row.command === "build" ? "build" : "serve";
      const { base } = await createConfig({ command, mode: "release" });
      expect(base).toBe(row.base);
      if (row.base === "./") relative = base;
    }
    assert.ok(relative);
    return relative;
  } finally {
    if (prior === undefined) delete process.env.SEMIO_STATIC_SITE;
    else process.env.SEMIO_STATIC_SITE = prior;
  }
};

test("Architect loads a lazy chunk and its CSS from a versioned Pages release", async () => {
  const base = await staticBase();
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const dir = await mkdtemp(join(generated, "pages-vite-"));
  try {
    const source = join(dir, "source");
    const output = join(dir, "build");
    const packed = join(dir, "packed");
    await mkdir(source);
    await writeFile(join(source, "index.html"), '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Fixture</title></head><body><button type="button" disabled>Preview</button><script type="module" src="/main.js"></script></body></html>');
    await writeFile(join(source, "main.js"), 'const button = document.querySelector("button"); button.onclick = async () => (await import("./preview.js")).open(); button.disabled = false;');
    await writeFile(join(source, "preview.js"), 'import "./preview.css"; export function open() { document.body.dataset.preview = "ready"; }');
    await writeFile(join(source, "preview.css"), 'body[data-preview="ready"] { color: ' + cases.style + '; }');
    await build({ configFile: false, root: source, base, logLevel: "silent", build: { outDir: output, assetsDir: cases.assetDirectory } });
    await packStaticSite({ source: output, out: packed, versioned: { stableRoots: [] } });
    const staging = await serveStaticSite(packed);
    try {
      const browser = await chromium.launch({ channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
      try {
        const page = await browser.newPage();
        const errors: string[] = [];
        const assets: string[] = [];
        page.on("pageerror", error => errors.push(error.message));
        page.on("response", response => {
          if (response.status() >= 400) errors.push(response.url());
          assets.push(decodeURIComponent(new URL(response.url()).pathname));
        });
        await page.goto(staging.origin);
        try {
          await page.getByRole("button", { name: "Preview" }).click({ timeout: 5000 });
          await page.locator('body[data-preview="ready"]').waitFor({ timeout: 5000 });
        } catch (error) {
          throw new Error(JSON.stringify({ errors, assets }), { cause: error });
        }
        const color = await page.locator("body").evaluate(node => getComputedStyle(node).color);
        expect(color).toBe(cases.style);
        expect(errors).toEqual([]);
        expect(assets.some(path => path.startsWith("/r/") && path.includes(cases.assetDirectory) && path.endsWith(".css"))).toBe(true);
      } finally { await browser.close(); }
    } finally { staging.server.closeAllConnections(); staging.server.close(); }
  } finally { await rm(dir, { recursive: true, force: true }); }
}, 30_000);
