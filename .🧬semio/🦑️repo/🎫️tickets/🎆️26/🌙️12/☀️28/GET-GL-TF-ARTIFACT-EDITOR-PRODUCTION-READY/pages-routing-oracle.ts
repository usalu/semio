import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { JSDOM } from "jsdom";
import deepLink from "./pages-deep-link.json" with { type: "json" };

const site = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site");
const { staticSiteNotFoundHtml } = await import(resolve(site, "🟦️.ts"));
const { closeStaticSite, serveStaticSite } = await import(resolve(site, "🗄️host/🟦️.ts"));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(resolve(generated, "r-"));
const index = `<!doctype html><html><head><script type="module" src="${deepLink.relativeAsset}"></script></head><body></body></html>`;
try {
  await mkdir(resolve(folder, "assets"));
  await writeFile(resolve(folder, "index.html"), index);
  await writeFile(resolve(folder, "404.html"), staticSiteNotFoundHtml(index));
  await writeFile(resolve(folder, deepLink.relativeAsset), "export const test = true;");
  const { server, origin } = await serveStaticSite(folder);
  try {
    assert.equal((await fetch(origin)).status, 200);
    const url = new URL(deepLink.path + deepLink.query + deepLink.fragment, origin);
    const response = await fetch(url);
    assert.equal(response.status, 404);
    const page = new JSDOM(await response.text(), { url: url.href });
    try {
      assert.equal(page.window.location.href, url.href);
      assert.equal(page.window.document.baseURI, origin + "/");
      const script = page.window.document.querySelector("script");
      assert.equal(script?.src, origin + "/" + deepLink.relativeAsset);
      assert.equal(page.window.document.querySelector('meta[name="robots"]')?.getAttribute("content"), "noindex");
      assert.equal((await fetch(script!.src)).status, 200);
    } finally {
      page.window.close();
    }
  } finally {
    await closeStaticSite(server);
  }
} finally {
  await rm(folder, { recursive: true, force: true });
}
console.log("The Pages fallback preserves its deep link and resolves its editor assets from the domain root.");
