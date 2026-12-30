import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createServer } from "node:http";
import { createRequire } from "node:module";

const ticket = dirname(fileURLToPath(import.meta.url));
const repository = ticket.slice(0, ticket.indexOf("/.🧬semio/"));
const plugin = resolve(repository, "✏️s/🔌️plugins/📑️tender");
const local = path => import(pathToFileURL(resolve(plugin, path)));
const { example } = await local("demo.ts");
const { withoutPricing } = await local("pdf-bills.ts");
const { writeXml } = await local("formats/xml.ts");
const generated = resolve(ticket, "🗑️generated");
const root = resolve(process.argv[2] || resolve(generated, "current"));
const output = resolve(generated, "ref-browser");
await mkdir(output, { recursive: true });
const { chromium } = createRequire(resolve(plugin, "build.mjs"))("playwright");
const server = createServer(async (req, res) => {
  try {
    const name = basename(new URL(req.url, "http://localhost").pathname) || "index.html";
    const mime = { html: "text/html", js: "text/javascript", css: "text/css", json: "application/json", webmanifest: "application/manifest+json", svg: "image/svg+xml", txt: "text/plain" }[name.split(".").pop()];
    if (!mime) throw Error("Unsupported asset");
    res.setHeader("Content-Type", mime);
    res.end(await readFile(resolve(root, name)));
  } catch { res.writeHead(404).end(); }
});
await new Promise(r => server.listen(0, "127.0.0.1", r));
const browser = await chromium.launch({ channel: "chrome" });
try {
  for (const locale of ["en-US", "de-CH"]) {
    const reference = { name: `${locale}-reference.x83`, mimeType: "application/xml", buffer: Buffer.from(writeXml(withoutPricing(example(locale.startsWith("de"))), "gaeb", "83")) };
    await writeFile(resolve(output, reference.name), reference.buffer);
    const context = await browser.newContext({ locale, viewport: { width: 390, height: 844 }, acceptDownloads: true });
    const page = await context.newPage();
    page.setDefaultTimeout(15000);
    try {
      await page.goto(`http://127.0.0.1:${server.address().port}/`);
      await page.waitForFunction(() => navigator.serviceWorker.controller !== null);
      await context.setOffline(true);
      await page.reload();
      await page.locator("[data-action=export]").click();
      await page.locator("dialog [data-action=bid]").click();
      await page.locator("dialog [name=bidFormat]").selectOption("x85");
      await page.locator("#bidReference").setInputFiles(reference);
      for (const [name, value] of Object.entries({ name: "Bidder North", street: "Main Street 1", postalCode: "8000", city: "Zurich", bidCountry: "Switzerland", bidDate: "2026-12-28" }))
        await page.locator(`dialog [name=${name}]`).fill(value);
      await page.locator("dialog button[type=submit]").click();
      await page.locator("#alternativePreview").waitFor();
      const changes = page.locator("#referenceChanges");
      await changes.waitFor();
      assert.ok((await changes.innerText()).trim(), "reference changes are visible in preview");
      const files = [];
      for (const [action, suffix] of [["savealternative", ".x85"], ["altpair", ".x85.zip"], ["altpdf", ".pdf"], ["altlayout", ".layout.json"], ["altzip", ".tender.zip"]]) {
        const [download] = await Promise.all([page.waitForEvent("download"), page.locator(`[data-action=${action}]`).click()]);
        const name = download.suggestedFilename();
        assert.ok(name.toLowerCase().endsWith(suffix), name);
        const buffer = await readFile(await download.path());
        assert.ok(buffer.length > 0);
        await writeFile(resolve(output, `${locale}-${name}`), buffer);
        files.push({ name, buffer });
      }
      assert.match(files[0].buffer.toString(), /<DP>85<\/DP>/);
      await page.locator("dialog [data-action=close]").click();
      for (const [index, file] of files.entries()) {
        await page.locator("#file").setInputFiles(file);
        if (index === 0) {
          await page.locator("#resolveReference").waitFor();
          const picker=page.locator("#resolveReference");
          await picker.setInputFiles({...reference,buffer:Buffer.from(reference.buffer.toString().replace("<NamePrj>","<NamePrj>Other "))});
          await page.waitForFunction(()=>document.querySelector("#referenceStatus")?.textContent?.trim());
          await picker.setInputFiles(reference);
        }
        await page.locator("#alternativeDetails").waitFor();
        assert.match(await page.locator("#alternativeDetails").innerText(), /Bidder North/i, file.name);
        await page.locator("#referenceChanges").waitFor();
        assert.ok((await page.locator("#referenceChanges").innerText()).trim(), file.name);
        await page.locator("#referenceChanges select").selectOption("Identical");
        assert.ok(await page.locator("#referenceChanges li").count());
        for(const [action,expected] of [["rawrequest",reference.buffer],["rawbid",files[0].buffer]]) {
          const [original]=await Promise.all([page.waitForEvent("download"),page.locator("[data-action="+action+"]").click()]);
          assert.deepEqual(await readFile(await original.path()),expected);
        }
        await page.locator("[data-action=comparealternative]").click();
        await page.locator("#altReadback").waitFor();
        assert.match(await page.locator("#altComparison").innerText(),/0[,.]00/);
        await page.locator("[data-action=editalternative]").click();
        assert.equal(await page.inputValue('[name=name]'),"Bidder North");
        assert.equal(await page.inputValue('[name=bidCountry]'),"Switzerland");
        assert.equal(await page.inputValue('[name=bidDate]'),"2026-12-28");
        await page.fill('[name=name]',"Bidder East");
        await page.locator("dialog button[type=submit]").click();
        await page.locator("#alternativePreview").waitFor();
        assert.match(await page.locator("#alternativePreview").innerText(),/Bidder East/);
        await page.locator("#referenceChanges").waitFor();
        await page.locator("dialog [data-action=close]").first().click();
        await page.locator("#alternativeDetails").waitFor({state:"hidden"});
      }
      await page.locator("#file").setInputFiles(files[1]);
      await page.locator("#retain").check();
      await page.locator('dialog [data-action="separate"]').click();
      await page.locator("dialog").waitFor({state:"hidden"});
      await page.reload();
      await page.locator('[data-action="export"]').click();
      await page.locator('dialog [data-action="history"]').click();
      const [original]=await Promise.all([page.waitForEvent("download"),page.locator("[data-action^=original-]").first().click()]);
      assert.deepEqual(await readFile(await original.path()),files[1].buffer);
      await page.locator('[data-action="export"]').click();
      await page.locator('dialog [data-action="history"]').click();
      await page.locator("[data-action^=refreshalternative-]").first().click();
      await page.locator("[name=bidCountry]").waitFor();
      assert.equal(await page.inputValue("[name=bidCountry]"),"Switzerland");
      assert.equal(await page.inputValue("[name=name]"),"Bidder North");
      await page.locator("dialog button[type=submit]").click();
      await page.locator("#referenceChanges").waitFor();
      console.log(`${locale}: reference alternative journey passed`);
    } finally { await context.close(); }
  }
} finally { await browser.close(); server.close(); }
