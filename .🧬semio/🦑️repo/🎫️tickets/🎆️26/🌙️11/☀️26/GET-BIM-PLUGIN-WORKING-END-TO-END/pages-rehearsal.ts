import assert from "node:assert/strict";
import { mkdtemp, mkdir, readFile, rm, rmdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const publisher = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts");
const { publishSiteV1 } = await import(pathToFileURL(publisher).href);
const siteRoot = resolve("✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🌐️site");
const site = JSON.parse(await readFile(join(siteRoot, "🔣️.json"), "utf8"));
const generated = join(import.meta.dirname, "🗑️generated");
await mkdir(generated, { recursive: true });
const work = await mkdtemp(join(generated, "pages-rehearsal-"));
try {
  const buildOutput = join(work, "build");
  const destination = join(work, "pages");
  await mkdir(buildOutput);
  await writeFile(join(buildOutput, "index.html"), '<!doctype html><html lang="en"><head><title>Shell</title></head><body><div id="root"></div></body></html>');
  const request = { buildOutput, destination, site, siteRoot };
  const plan = await publishSiteV1({ ...request, dryRun: true });
  const applied = await publishSiteV1(request);
  assert.deepEqual(applied.files, plan.files);
  await Promise.all([".nojekyll", "index.html", "404.html", "site/bim.svg", "site/icon.svg"].map((file) => readFile(join(destination, file))));
  const repeated = await publishSiteV1({ ...request, dryRun: true });
  assert.equal(repeated.written.length, 0);
  assert.equal(repeated.unchanged.length, applied.files.length);
  console.log(`BIM Pages rehearsal passed for ${applied.files.length} files`);
} finally {
  await rm(work, { recursive: true, force: true });
  await rmdir(generated).catch((error: NodeJS.ErrnoException) => {
    if (error.code !== "ENOTEMPTY" && error.code !== "ENOENT") throw error;
  });
}
