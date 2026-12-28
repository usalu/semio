import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { JSDOM } from "jsdom";
import Ajv from "ajv";

const owner = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site");
const fixture = JSON.parse(await readFile(join(owner, "🧪️tests/🔣️.json"), "utf8"));
const schema = JSON.parse(await readFile(join(owner, "🧬️schema/🔣️.json"), "utf8"));
const validate = new Ajv({ strict: false }).compile(schema);
const { publishSiteV1 } = await import(pathToFileURL(join(owner, "📤️publication/🟦️.ts")).href);
const work = await mkdtemp(join(import.meta.dir, "🗑️generated/site-release-rehearsal-"));
const build = join(work, "build"), pictures = join(work, "pictures");
const entry = "assets/entry.js";

async function put(root, path, text) {
  const target = join(root, path);
  await mkdir(dirname(target), { recursive: true });
  await writeFile(target, text);
}

try {
  await put(build, "index.html", `<!DOCTYPE html><html><head><title>Fixture</title></head><body><div id="root"></div><script type="module" src="/${entry}"></script></body></html>`);
  await put(build, entry, 'document.documentElement.dataset.fixtureModule = "ready";');
  for (const picture of fixture.pictures) await put(pictures, picture, '<svg xmlns="http://www.w3.org/2000/svg"/>');
  for (const releaseAssets of [false, true]) {
    const destination = join(work, String(releaseAssets));
    const site = { ...fixture.site, staticLocalStorage: true, releaseAssets, budgetBytes: 4_000_000 };
    const request = { buildOutput: build, siteRoot: pictures, destination, site };
    assert.equal(validate(site), !releaseAssets);
    if (releaseAssets) {
      await assert.rejects(publishSiteV1(request), /Invalid site declaration/);
      await assert.rejects(readFile(join(destination, "index.html")), { code: "ENOENT" });
      console.log(JSON.stringify({ releaseAssets, rejectedBeforeWrite: true }));
      continue;
    }
    const result = await publishSiteV1(request);
    const output = result.files.find(row => row.path.endsWith("semio-site.json")).path;
    const manifest = JSON.parse(await readFile(join(destination, output), "utf8"));
    assert.deepEqual(manifest.entries, ["/" + entry]);
    const markup = await readFile(join(destination, fixture.site.editors[0].variant, "index.html"), "utf8");
    const { window } = new JSDOM(markup);
    const boot = window.document.querySelector('script[src$="/semio-boot.js"]').getAttribute("src");
    window.close();
    assert.equal(boot, "/" + output.replace(/semio-site\.json$/, "semio-boot.js"));
    const entryExists = result.files.some(row => "/" + row.path === manifest.entries[0]);
    assert.equal(entryExists, !releaseAssets);
    console.log(JSON.stringify({ releaseAssets, boot, entry: manifest.entries[0], entryExists }));
  }
} finally {
  await rm(work, { recursive: true, force: true });
}
