import { afterAll, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { unzipSync } from "fflate";
import { chromium, type Browser } from "playwright";
import { prepareUnicodePathFixtures } from "./ifc-zip-unicode-path-fixtures.mjs";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const generated = join(import.meta.dirname, "🗑️generated");
const unicodeFixtures = await prepareUnicodePathFixtures(process.env.IFC_UNICODE_PATH_CAPTURE_DIR);
afterAll(unicodeFixtures.close);
const unicodeCapture = unicodeFixtures.directory;
const scenarios = [{
  title: "IFCZIP honors the filename encoding flag and preserves the imported model",
  capture: resolve(process.env.IFC_CAPTURE_DIR ?? join(generated, "ifc-zip-filename")),
  oracleFile: "oracle.json",
  archives: ["cp437-cafe.ifczip", "utf8-cafe.ifczip"],
  refused: "invalid-utf8.ifczip",
  filename: "café.ifc",
}, {
  title: "IFCZIP honors a verified Unicode Path and refuses conflicting headers",
  capture: unicodeCapture,
  oracleFile: "unicode-path-oracle.json",
  archives: ["both-cp437.ifczip", "central-ascii.ifczip"],
  refused: "conflicting-alternates.ifczip",
  filename: "élément.ifc",
}, {
  title: "IFCZIP preserves interior U+FEFF and refuses a leading U+FEFF ambiguity",
  capture: unicodeCapture,
  oracleFile: "unicode-path-oracle.json",
  archives: ["bom-interior-flagged.ifczip"],
  refused: "bom-conflicting-alternates.ifczip",
  filename: "model\uFEFF.ifc",
  browserMaySanitizeFilename: true,
}];
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

for (const { title, capture, oracleFile, archives, refused, filename, browserMaySanitizeFilename } of scenarios) test(title, async () => {
  const oracle = JSON.parse(await readFile(join(capture, oracleFile), "utf8")) as { sourceSha256: string };
  const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
  const { server, origin } = await serveStaticSite(directory);
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    for (const archive of archives) {
      const page = await browser.newPage({ acceptDownloads: true });
      try {
        await page.goto(origin);
        await page.locator("#language").selectOption("en");
        await page.locator("#editor").waitFor({ state: "visible" });
        const input = page.locator("#file");
        await input.setInputFiles(join(capture, archive));
        const documentFilename = page.locator("#document-filename", { hasText: filename });
        await documentFilename.waitFor({ timeout: 5000 });
        expect(await documentFilename.textContent()).toBe(filename);
        await page.locator("#entity").selectOption("16");
        const name = page.locator("#name");
        expect(await name.inputValue()).toBe("Demo Wall");

        const download = async (control: string, filename: string) => {
          const [saved] = await Promise.all([page.waitForEvent("download"), page.locator(control).click()]);
          if (!browserMaySanitizeFilename) expect(saved.suggestedFilename()).toBe(filename);
          return readFile((await saved.path())!);
        };
        const original = await download("#export", filename);
        expect(sha256(original)).toBe(oracle.sourceSha256);
        await name.fill("Archive filename wall");
        await page.locator("#apply").click();
        const edited = await download("#export", filename);
        expect(edited.toString()).toBe(original.toString().replace("'Demo Wall'", "'Archive filename wall'"));
        const compressed = unzipSync(await download("#export-zip", filename.replace(/\.ifc$/u, ".ifczip")));
        expect(Object.keys(compressed)).toEqual([filename]);
        expect(Buffer.from(compressed[filename]!)).toEqual(edited);

        await input.setInputFiles(join(capture, refused));
        await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Could not open IFCZIP"));
        expect(await name.inputValue()).toBe("Archive filename wall");
        expect(await download("#export", filename)).toEqual(edited);
      } finally {
        await page.close();
      }
    }
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
}, 120000);
