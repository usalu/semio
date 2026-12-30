import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { build as viteBuild } from "vite";
import { promoteSiteV1, publishSiteV1, readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import fixture from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧪️tests/🔣️.json" with { type: "json" };
import { serveFlowSiteV1 } from "./serve.ts";

const routing = fileURLToPath(new URL("../../../../../../../../🧰️framework/🔨️modules/🖼️assets/🌐️published-page/🟦️.ts", import.meta.url));

test("the browser-checked release promotes unchanged and an open tab retains its lazy assets", async () => {
  const generated = join(import.meta.dir, "..", "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "rollover-"));
  const buildRoot = join(root, "build"), published = join(root, "publication"), candidate = join(root, "candidate");
  const siteRoot = join(root, "pictures");
  const requests: string[] = [];
  let server: ReturnType<typeof Bun.serve> | undefined;
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  let preview: Awaited<ReturnType<typeof serveFlowSiteV1>> | undefined;
  try {
    await Promise.all([mkdir(buildRoot), mkdir(siteRoot)]);
    for (const picture of fixture.pictures) await writeFile(join(siteRoot, picture), '<svg xmlns="http://www.w3.org/2000/svg"/>');
    await writeFile(join(buildRoot, "index.html"), '<!doctype html><html><head><title>Flow release probe</title></head><body><div id="root"></div><script type="module" src="/boot.ts"></script></body></html>');
    await writeFile(join(buildRoot, "boot.ts"), [
      'import "published-page";',
      'document.querySelector("#root").innerHTML = "<button>Read value</button><output></output>";',
      'document.querySelector("button").onclick = async () => { const { read } = await import("./lazy"); document.querySelector("output").value = await read(); };',
    ].join("\n"));
    await writeFile(join(buildRoot, "lazy.ts"), [
      'import icon from "./value.txt?url";',
      'export async function read() { return await (await fetch(icon)).text() + "/" + await (await fetch("/api/catalog")).text(); }',
    ].join("\n"));

    const release = async (label: string, destination: string) => {
      await writeFile(join(buildRoot, "value.txt"), label);
      await viteBuild({ root: buildRoot, configFile: false, base: "./", logLevel: "silent", resolve: { alias: { "published-page": routing } }, build: { assetsInlineLimit: 0 } });
      return publishSiteV1({ buildOutput: join(buildRoot, "dist"), siteRoot, destination, site: { ...fixture.site, releaseAssets: true, editors: fixture.site.editors.slice(0, 1) } });
    };
    const first = await release("first", published);
    server = Bun.serve({ hostname: "127.0.0.1", port: 0, async fetch(request) {
      const path = decodeURIComponent(new URL(request.url).pathname);
      requests.push(path);
      if (path === "/api/catalog") return new Response("catalog");
      const file = Bun.file(join(published, path === "/" ? "index.html" : path));
      return await file.exists() ? new Response(file) : new Response(Bun.file(join(published, "404.html")), { status: 404 });
    } });
    browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    const firstTab = await browser.newPage();
    await firstTab.goto(server.url.href);
    await firstTab.getByRole("button", { name: "Read value" }).waitFor();
    expect(requests.some((path) => path.endsWith(".txt"))).toBe(false);
    const second = await release("second", candidate);
    expect(first.release).not.toBe(second.release);
    const receiptSha256 = createHash("sha256").update(await readFile(join(candidate, SITE_MANIFEST))).digest("hex");
    const checked = await readSitePromotionCandidateV1(candidate, receiptSha256);
    preview = await serveFlowSiteV1(candidate, 0, new Map(checked.files.map(({ path, sha256 }) => [path, sha256])));
    const previewTab = await browser.newPage();
    await previewTab.route("**/api/catalog", (route) => route.fulfill({ body: "catalog" }));
    await previewTab.goto(preview.origin.href);
    await previewTab.getByRole("button", { name: "Read value" }).click();
    await previewTab.waitForFunction(() => document.querySelector("output")?.textContent === "second/catalog");
    await previewTab.close();
    const promoted = await promoteSiteV1({ candidate, receiptSha256, destination: published });
    expect(promoted.release).toBe(second.release);
    expect(await readFile(join(published, "index.html"))).toEqual(await readFile(join(candidate, "index.html")));

    await firstTab.getByRole("button", { name: "Read value" }).click();
    await firstTab.waitForFunction(() => document.querySelector("output")?.textContent === "first/catalog");
    const nextTab = await browser.newPage();
    await nextTab.goto(server.url.href);
    await nextTab.getByRole("button", { name: "Read value" }).click();
    await nextTab.waitForFunction(() => document.querySelector("output")?.textContent === "second/catalog");
    expect(requests.filter((path) => path.endsWith(".txt")).map((path) => path.split("/")[2])).toEqual([first.release, second.release]);
    expect(requests.filter((path) => path.endsWith("/api/catalog"))).toEqual(["/api/catalog", "/api/catalog"]);
    const unknown = await nextTab.goto(new URL("/unknown/path", server.url).href);
    expect(unknown?.status()).toBe(404);
    await nextTab.getByRole("navigation").getByRole("link").click();
    expect(new URL(nextTab.url()).pathname).toBe("/");
  } finally {
    await browser?.close();
    await preview?.close();
    server?.stop(true);
    await rm(root, { force: true, recursive: true });
  }
}, 30_000);
