/** 🛡️ Keeps ambiguous native column material associations out of the editor. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { test } from "bun:test";
import { chromium } from "playwright";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";
import material from "./ifc-column-material.json";

const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? "");
const expected = process.env.IFC_EXPECTED_MANIFEST_SHA256 ?? "";
const fixture = process.env.IFC_COLUMN_SECTION_BEFORE_CAPTURE ?? "";
const fixturePin = process.env.IFC_COLUMN_SECTION_BEFORE_SHA256 ?? "";

test("material GlobalId collision leaves the column inspectable and the original IFC export intact", async () => {
  assert.match(expected, /^[0-9a-f]{64}$/u);
  assert.match(fixturePin, /^[0-9a-f]{64}$/u);
  assert.equal((await inspectStandaloneIfcPages(candidate)).sha256, expected);
  const bytes = await readFile(fixture);
  assert.equal(createHash("sha256").update(bytes).digest("hex"), fixturePin);
  const source = bytes.toString("utf8");
  const neighboringIdentity = /^#50=IFCCOLUMN\('([0-9A-Za-z_$]{22})',/mu.exec(source)?.[0];
  assert.ok(neighboringIdentity && !neighboringIdentity.includes(material.relationGuid));
  assert.ok(source.includes(`#52=IFCRELASSOCIATESMATERIAL('${material.relationGuid}',$,$,$,(#39),#51);`));
  const withNeighbor = (guid: string) => Buffer.from(source.replace(neighboringIdentity, `#50=IFCCOLUMN('${guid}',`));
  const identical = withNeighbor(material.relationGuid);
  const differentCase = withNeighbor(material.relationGuid.toLowerCase());
  assert.notDeepEqual(identical, differentCase);

  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch().catch(async error => {
    await closeStaticSite(server);
    throw error;
  });
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    const unexpected: string[] = [];
    page.on("pageerror", error => unexpected.push(error.message));
    page.setDefaultTimeout(7500);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.waitForFunction(() => typeof document.querySelector<HTMLInputElement>("#file")?.onchange === "function");

    const inspect = async (name: string, buffer: Buffer) => {
      await page.locator("#file").setInputFiles({ name, mimeType: "application/x-ifc", buffer });
      await page.locator("#document-filename").getByText(name, { exact: true }).waitFor();
      await page.locator("#entity").selectOption("39");
      await page.locator("#inspect-geometry").click();
    };
    const download = async () => {
      const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      const path = await file.path();
      assert.ok(path);
      return readFile(path);
    };

    await inspect("colliding-material-guid.ifc", identical);
    await page.locator("#geometry-result").getByText("No independently editable extrusion", { exact: true }).waitFor();
    assert.equal(await page.locator("#entity").inputValue(), "39");
    assert.ok(await page.locator("#beam-section-fields").isHidden());
    assert.ok(await page.locator("#extrusion-apply").isHidden());
    assert.ok(await page.locator("#undo").isDisabled());
    assert.deepEqual(await download(), identical);

    await inspect("distinct-material-guid.ifc", differentCase);
    await page.locator("#beam-section-fields").waitFor();
    assert.equal(await page.locator("#extrusion-depth").inputValue(), "4");
    assert.equal(await page.locator("#beam-section-width").inputValue(), "0.4");
    assert.equal(await page.locator("#beam-section-height").inputValue(), "0.6");
    assert.deepEqual(await download(), differentCase);
    if (process.env.IFC_COLUMN_REQUIRE_FINITE_PREVIEW === "1") {
      const width = page.locator("#beam-section-width");
      for (const [locale, message] of [
        ["en", "The edited column section cannot be safely displayed."],
        ["de", "Der geänderte Stützenquerschnitt kann nicht sicher dargestellt werden."],
      ] as const) {
        await width.fill("1e-20");
        await page.locator("#language").selectOption(locale);
        assert.equal(await width.inputValue(), "1e-20");
        await page.locator("#extrusion-apply").click();
        await page.locator("#status").getByText(message, { exact: true }).waitFor();
        assert.equal(await page.locator("#entity").inputValue(), "39");
        assert.ok(await page.locator("#undo").isDisabled());
        assert.deepEqual(await download(), differentCase);
      }
    }
    assert.deepEqual(unexpected, []);
    assert.equal((await inspectStandaloneIfcPages(candidate)).sha256, expected);
  } finally {
    try { await browser.close(); }
    finally { await closeStaticSite(server); }
  }
}, 30_000);
