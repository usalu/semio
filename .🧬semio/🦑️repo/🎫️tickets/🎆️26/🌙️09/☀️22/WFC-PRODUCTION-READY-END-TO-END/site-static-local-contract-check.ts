import assert from "node:assert/strict";
import { assertHttpReceiptAssetsV1 } from "./wfc-http-receipt.ts";
import httpCases from "./wfc-http-receipt-cases.json" with { type: "json" };
import httpSchema from "./wfc-http-receipt-cases.schema.json" with { type: "json" };
import { createHash, webcrypto } from "node:crypto";
import { get } from "node:http";
import { cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { JSDOM } from "jsdom";
import Ajv from "ajv";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };
import { listBuildOutputV1, publishSiteV1, promoteSiteV1, readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { servePackedSiteV1 } from "./wfc-packed-receipt.ts";
import { packedDescriptorPathV1 } from "./wfc-packed-label.ts";
import labelCases from "./wfc-packed-label-cases.json" with { type: "json" };
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json" with { type: "json" };
const output = resolve(import.meta.dir, "🗑️generated"), root = await mkdtemp(join(output, "site-contract-")), build = join(root, "build"), candidate = join(root, "candidate"), destination = join(root, "destination"), siteRoot = resolve(import.meta.dir, "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site");
try {
  await mkdir(build); await mkdir(destination);
  const validate = new Ajv({ strict: false }).compile(schema);
  assert.ok(validate(site));
  assert.equal(validate({ ...site, url: "http://wfc.semio-tech.com" }), false);
  assert.equal(validate({ ...site, url: undefined }), false);
  await writeFile(join(build, "index.html"), '<!doctype html><html><head><title>Shell</title></head><body><div id="root"></div><script type="module" src="/boot.js"></script></body></html>');
  await writeFile(join(build, "boot.js"), "export {};\n");
  await writeFile(join(destination, "CNAME"), "site.example"); await writeFile(join(destination, "README.md"), "protected");
  const descriptorPath = packedDescriptorPathV1(), descriptorFile = join(build, descriptorPath);
  const staticDescriptor = JSON.stringify(labelCases.descriptor);
  await mkdir(dirname(descriptorFile), { recursive: true });
  await writeFile(descriptorFile, staticDescriptor);
  await publishSiteV1({ buildOutput: build, siteRoot, site, destination: candidate });
  const landing = new JSDOM(await readFile(join(candidate, "index.html"), "utf8")).window.document;
  assert.equal(landing.querySelectorAll("nav li svg.picture").length, site.editors.length);
  assert.ok(landing.querySelector("h1"));
  assert.equal(landing.querySelector('meta[property="og:image"]')?.getAttribute("content"), "https://wfc.semio-tech.com/site/card.png");
  assert.deepEqual(await readFile(join(candidate, "site/card.png")), await readFile(join(siteRoot, "card.png")));
  for (const editor of site.editors) {
    const page = new JSDOM(await readFile(join(candidate, editor.variant, "index.html"), "utf8")).window.document;
    assert.ok(page.querySelector("[data-site-loading] svg.picture"), editor.variant);
    assert.equal(page.querySelector('link[rel="canonical"]')?.getAttribute("href"), `https://wfc.semio-tech.com/${editor.variant}/`);
    assert.equal(page.querySelector('link[rel="icon"]')?.getAttribute("href"), "/site/" + editor.variant + ".svg");
  }
  const pin = createHash("sha256").update(await readFile(join(candidate, SITE_MANIFEST))).digest("hex");
  const receipt = await readSitePromotionCandidateV1(candidate, pin); assert.ok(receipt.files.length > 0);
  const [listed] = receipt.files.filter(file => file.path === descriptorPath);
  assert.equal(listed?.sha256, createHash("sha256").update(staticDescriptor).digest("hex"));
  const staticHost = await servePackedSiteV1(candidate, pin);
  try {
    assert.equal((await staticHost.readWfcDescriptor()).toString("utf8"), staticDescriptor);
    assert.ok(new Ajv().validate(httpSchema, httpCases));
    assert.deepEqual(httpCases.cases.slice(0, 10).map(row => row.request), site.editors.flatMap(editor => ["/" + editor.variant + "/", "/site/" + editor.variant + ".svg"]));
    await assertHttpReceiptAssetsV1(staticHost.origin, receipt.files, httpCases.cases);
    const oracle = async (path: string): Promise<Buffer> => new Promise((resolve, reject) => {
      get(new URL(path, staticHost.origin), { headers: { "accept-encoding": "identity" } }, response => {
        if (response.statusCode !== 200) { reject(Error("Unexpected HTTP status " + response.statusCode)); response.resume(); return; }
        const chunks: Buffer[] = []; response.on("data", chunk => chunks.push(Buffer.from(chunk))); response.on("end", () => resolve(Buffer.concat(chunks))); response.on("error", reject);
      }).on("error", reject);
    });
    for (const row of httpCases.cases) {
      const bytes = await oracle(row.request), listed = receipt.files.find(file => file.path === row.receipt)!;
      assert.equal(bytes.length, listed.bytes);
      assert.equal(Buffer.from(await webcrypto.subtle.digest("SHA-256", bytes)).toString("hex"), listed.sha256);
    }
    const wrong = receipt.files.map(file => file.path === "boot.js" ? { ...file, sha256: "0".repeat(64) } : file);
    await assert.rejects(assertHttpReceiptAssetsV1(staticHost.origin, wrong, [{ request: "/boot.js", receipt: "boot.js" }]), /Asset digest/);
    await assert.rejects(assertHttpReceiptAssetsV1(staticHost.origin, receipt.files, [{ request: "/missing.js", receipt: "boot.js" }]), /Asset response/);
    await assert.rejects(assertHttpReceiptAssetsV1(staticHost.origin, receipt.files, [{ request: "https://other.invalid/boot.js", receipt: "boot.js" }]), /verified host/);
  }
  finally { await staticHost.close(); }
  await assert.rejects(readSitePromotionCandidateV1(candidate, "0".repeat(64)), /digest differs/);
  const icon = join(candidate, "site/icon.svg"), original = await readFile(icon);
  await writeFile(icon, "tampered"); await assert.rejects(readSitePromotionCandidateV1(candidate, pin), /digest changed/); await writeFile(icon, original);
  await assert.rejects(publishSiteV1({ buildOutput: build, siteRoot, site: { ...site, card: "missing.png" }, destination: candidate }), /Site card/);
  await assert.rejects(publishSiteV1({ buildOutput: build, siteRoot, site: { ...site, url: "https://user@wfc.semio-tech.com" }, destination: candidate }), /HTTPS origin/);
  const { url: _url, ...withoutUrl } = site;
  await assert.rejects(publishSiteV1({ buildOutput: build, siteRoot, site: withoutUrl, destination: candidate }), /Invalid site declaration|HTTPS origin/);
  const brokenSite = join(root, "broken-site");
  await cp(siteRoot, brokenSite, { recursive: true });
  await writeFile(join(brokenSite, "card.png"), Buffer.from("not a png"));
  await assert.rejects(publishSiteV1({ buildOutput: build, siteRoot: brokenSite, site, destination: candidate }), /Site card/);
  await cp(join(siteRoot, "card.png"), join(brokenSite, "card.png"));
  await writeFile(join(brokenSite, site.editors[0].picture), '<svg viewBox="0 0 1 1"><script/></svg>');
  await assert.rejects(publishSiteV1({ buildOutput: build, siteRoot: brokenSite, site, destination: candidate }), /script/);
  assert.equal(createHash("sha256").update(await readFile(join(candidate, SITE_MANIFEST))).digest("hex"), pin);
  await promoteSiteV1({ candidate, receiptSha256: pin, destination });
  assert.equal(await readFile(join(destination, "CNAME"), "utf8"), "site.example"); assert.equal(await readFile(join(destination, "README.md"), "utf8"), "protected");
  assert.deepEqual(await readFile(join(destination, SITE_MANIFEST)), await readFile(join(candidate, SITE_MANIFEST)));
  const versioned = join(root, "versioned");
  const releaseSite = { ...site, staticLocalStorage: false, releaseAssets: true };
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
