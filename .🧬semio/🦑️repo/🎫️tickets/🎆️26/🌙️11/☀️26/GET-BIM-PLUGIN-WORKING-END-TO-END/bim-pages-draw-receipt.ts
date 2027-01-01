import assert from "node:assert/strict";
import { pagesWindowSurface, pagesWorldDrawReceipt } from "./site/window-surface.mjs";
import fixture from "./pages-smoke.json" with { type: "json" };
import { closeStaticSite, serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { browserLaunchOptionsV1, launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const folder = process.argv[2]!;
const expected = process.argv[3]!;
assert.match(expected, /^[a-f0-9]{64}$/u);
const release = Bun.file(folder + "/release.json");
assert.equal(Bun.SHA256.hash(await release.bytes(), "hex"), expected);
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
const site = await serveStaticSite(folder);
try {
  const descriptor = await fetch(new URL("release.json", site.origin));
  assert.equal(descriptor.status, 200);
  assert.equal(Bun.SHA256.hash(await descriptor.bytes(), "hex"), expected);
  const browser = await launchBrowserV1(browserLaunchOptionsV1());
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 960 }, locale: "en-US" });
    const target = new URL("/", site.origin);
    target.searchParams.set("example", fixture.example);
    const waits = Promise.withResolvers<string>();
    page.on("console", event => { if (event.type() === "error" && event.text().includes("plugin.actor-trapped")) waits.resolve(event.text()); });
    const startup = (async () => {
      assert.equal((await page.goto(target.href, { waitUntil: "domcontentloaded", timeout: 120000 }))?.status(), 200);
      await page.locator('button[data-app-id="s.bim.model@1/*#editor"][aria-pressed="true"]').waitFor({ timeout: 180000 });
      const selector = pagesWindowSurface("bim-edit-world");
      await page.locator(selector).first().locator("canvas[data-world-geometry-drawn]").waitFor({ timeout: 60000 });
      const result = await page.evaluate(({ selector }) => {
        const element = document.querySelector(selector);
        const scene = element?.matches("[data-meshes-json]") ? element : element?.querySelector("[data-meshes-json]");
        const meshText = scene?.getAttribute("data-meshes-json") ?? "";
        const canvas = scene?.querySelector<HTMLCanvasElement>("canvas[data-world-geometry-drawn]");
        const instances = JSON.parse(scene?.getAttribute("data-instances-json") ?? "[]") as { id?: string; meshId?: string }[];
        return {
          surface: element?.getAttribute("data-surface-id"), meshBytes: meshText.length,
          indexedInline: /"indices"\s*:\s*\[\s*\d/u.test(meshText),
          revision: scene?.getAttribute("data-world-geometry-revision"), drawn: canvas?.dataset.worldGeometryDrawn,
          drawRevision: canvas?.dataset.worldGeometryRevision, vertices: canvas?.dataset.worldGeometryVertices,
          indexedMeshIds: instances.map(row => row.meshId),
          meshRecordFields: (JSON.parse(meshText || "[]") as Record<string, unknown>[]).map(row => Object.keys(row)),
        };
      }, { selector });
      const witnessed = await page.evaluate(`(${pagesWorldDrawReceipt})(${JSON.stringify(selector)}, ${JSON.stringify(fixture.mesh)})`);
      return { result, witnessed };
    })();
    const proof = await Promise.race([startup, waits.promise.then(message => { throw Error(message); })]);
    assert.equal(Bun.SHA256.hash(await release.bytes(), "hex"), expected);
    console.log(JSON.stringify({ baselineRelease: expected, ...proof }));
    assert.ok(proof.witnessed, "The revised witness did not accept the installed Editor's rendered drawing");
  } finally { await browser.close(); }
} finally { await closeStaticSite(site.server); }
