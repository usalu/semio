import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { JSDOM } from "jsdom";
import { listBuildOutputV1, publishSiteV1, promoteSiteV1, readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { servePackedSiteV1 } from "./wfc-packed-receipt.ts";
import { packedDescriptorPathV1 } from "./wfc-packed-label.ts";
import labelCases from "./wfc-packed-label-cases.json" with { type: "json" };
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json" with { type: "json" };
const output = resolve(import.meta.dir, "🗑️generated"), root = await mkdtemp(join(output, "site-contract-")), build = join(root, "build"), candidate = join(root, "candidate"), destination = join(root, "destination"), siteRoot = resolve(import.meta.dir, "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site");
try {
  await mkdir(build); await mkdir(destination);
  await writeFile(join(build, "index.html"), '<!doctype html><html><head><title>Shell</title></head><body><div id="root"></div></body></html>');
  await writeFile(join(destination, "CNAME"), "site.example"); await writeFile(join(destination, "README.md"), "protected");
  await publishSiteV1({ buildOutput: build, siteRoot, site, destination: candidate, pack: listBuildOutputV1 });
  const landing = new JSDOM(await readFile(join(candidate, "index.html"), "utf8")).window.document;
  assert.equal(landing.querySelectorAll("nav li svg.picture").length, site.editors.length);
  assert.ok(landing.querySelector("h1") && landing.querySelector(".title svg.glyph"));
  assert.deepEqual(await readFile(join(candidate, "site/card.png")), await readFile(join(siteRoot, site.card)));
  for (const editor of site.editors) {
    const page = new JSDOM(await readFile(join(candidate, editor.variant, "index.html"), "utf8")).window.document;
    assert.ok(page.querySelector("[data-site-loading] svg.picture"), editor.variant);
    assert.equal(page.querySelector('link[rel="icon"]')?.getAttribute("href"), "/site/" + editor.variant + ".svg");
    assert.ok((await readFile(join(candidate, "site", editor.variant + ".svg"), "utf8")).includes("prefers-color-scheme:dark"));
  }
  const pin = createHash("sha256").update(await readFile(join(candidate, SITE_MANIFEST))).digest("hex");
  const receipt = await readSitePromotionCandidateV1(candidate, pin); assert.ok(receipt.files.length > 0);
  await assert.rejects(readSitePromotionCandidateV1(candidate, "0".repeat(64)), /digest differs/);
  const icon = join(candidate, "site/icon.svg"), original = await readFile(icon);
  await writeFile(icon, "tampered"); await assert.rejects(readSitePromotionCandidateV1(candidate, pin), /digest changed/); await writeFile(icon, original);
  await assert.rejects(publishSiteV1({ buildOutput: build, siteRoot, site: { ...site, card: "missing.png" }, destination: candidate, pack: listBuildOutputV1 }), /Site card/);
  assert.equal(createHash("sha256").update(await readFile(join(candidate, SITE_MANIFEST))).digest("hex"), pin);
  await promoteSiteV1({ candidate, receiptSha256: pin, destination });
  assert.equal(await readFile(join(destination, "CNAME"), "utf8"), "site.example"); assert.equal(await readFile(join(destination, "README.md"), "utf8"), "protected");
  assert.deepEqual(await readFile(join(destination, SITE_MANIFEST)), await readFile(join(candidate, SITE_MANIFEST)));
  const versioned = join(root, "versioned"), descriptorPath = packedDescriptorPathV1(), descriptorFile = join(build, descriptorPath);
  await mkdir(dirname(descriptorFile), { recursive: true });
  const releaseSite = { ...site, releaseAssets: true };
  const olderDescriptor = JSON.stringify(labelCases.descriptor), activeDescriptor = JSON.stringify(labelCases.descriptor, null, 2);
  await writeFile(descriptorFile, olderDescriptor);
  const older = await publishSiteV1({ buildOutput: build, siteRoot, site: releaseSite, destination: versioned, pack: listBuildOutputV1 });
  await writeFile(descriptorFile, activeDescriptor);
  const active = await publishSiteV1({ buildOutput: build, siteRoot, site: releaseSite, destination: versioned, pack: listBuildOutputV1 });
  assert.ok(older.release && active.release && older.release !== active.release);
  assert.equal(await readFile(join(versioned, packedDescriptorPathV1(older.release)), "utf8"), olderDescriptor);
  const versionedPin = createHash("sha256").update(await readFile(join(versioned, SITE_MANIFEST))).digest("hex");
  const hosted = await servePackedSiteV1(versioned, versionedPin);
  try { assert.equal((await hosted.readWfcDescriptor()).toString("utf8"), activeDescriptor); }
  finally { await hosted.close(); }
  console.log(JSON.stringify({ result: "published-promoted", routes: site.editors.length, pin, versionedPin, activeRelease: active.release }));
} finally { await rm(root, { recursive: true, force: true }); }
