import assert from "node:assert/strict";
import { mkdtemp, mkdir, readFile, rm, rmdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inspectIfcPagesCandidate } from "./ifc-pages-size.ts";

const publisher = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts");
const { publishSiteV1, SITE_MANIFEST } = await import(pathToFileURL(publisher).href);
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const siteRoot = resolve("✏️s/🧑‍💻dev/🎭️variants/🏗️stdio-ifc/🌐️site");
const site = JSON.parse(await readFile(join(siteRoot, "🔣️.json"), "utf8"));
const generated = join(import.meta.dirname, "🗑️generated");
await mkdir(generated, { recursive: true });
const work = await mkdtemp(join(generated, "pages-rehearsal-"));
try {
  const buildOutput = join(work, "build");
  const destination = join(work, "pages");
  await mkdir(buildOutput);
  await writeFile(join(buildOutput, "index.html"), '<!doctype html><html lang="en"><head><title>Shell</title></head><body><div id="root"></div><script type="module" src="/entry.js"></script></body></html>');
  await writeFile(join(buildOutput, "entry.js"), "export {};\n");
  await assert.rejects(inspectIfcPagesCandidate(buildOutput), { code: "ENOENT" });
  const request = { buildOutput, destination, site, siteRoot, assetRoot: process.cwd() };
  const plan = await publishSiteV1({ ...request, dryRun: true });
  const applied = await publishSiteV1(request);
  assert.deepEqual(applied.files, plan.files);
  assert.equal((await inspectIfcPagesCandidate(destination)).count, applied.files.length + 1);
  await readFile(join(destination, SITE_MANIFEST));
  await Promise.all(["site/stdio-ifc-4x3.svg", "site/icon.svg"].map(file => readFile(join(destination, file))));
  const repeated = await publishSiteV1({ ...request, dryRun: true });
  assert.equal(repeated.written.length, 0);
  assert.equal(repeated.unchanged.length, applied.files.length);
  const { server, origin } = await serveStaticSite(destination);
  try {
    const entry = await fetch(new URL("/entry.js", origin));
    assert.equal(entry.status, 200);
    assert.match(entry.headers.get("content-type") ?? "", /javascript/u);
    const script = await readFile(join(destination, "entry.js"), "utf8");
    assert.match(script, /export \{\};\s*$/u);
    assert.equal(await entry.text(), script);
    const missing = await fetch(new URL("/missing-ifc-route/", origin));
    assert.equal(missing.status, 404);
    assert.match(await missing.text(), /id="semio-site-page"/u);
  } finally {
    await closeStaticSite(server);
  }
  console.log(`IFC Pages rehearsal passed for ${applied.files.length} files`);
} finally {
  await rm(work, { recursive: true, force: true });
  await rmdir(generated).catch((error: NodeJS.ErrnoException) => {
    if (error.code !== "ENOTEMPTY" && error.code !== "ENOENT") throw error;
  });
}
