/** 📏️ From which size on a full JSON copy no longer imports: the first n shape objects of a copy, into a new document or an emptied one, with the raw console
 * lines of a refusal. usage: full-copy-edge-run.mjs <url> <copy.json> <sizes,> <new|emptied>   VERIFY_RELOAD=1 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { close, session, sleep } from "./checks-lib.mjs";

const [url, file, sizes = "100,200,300,400,500", into = "new"] = process.argv.slice(2);
const full = JSON.parse(readFileSync(file, "utf8"));
const verifyReload = process.env.VERIFY_RELOAD === "1";
for (const n of sizes.split(",").map(Number)) {
  const copy = structuredClone(full), shape = copy.models.find(m => m.id === "spatial.shape").semioModel;
  shape.elements = shape.elements.slice(0, n);
  const buffer = Buffer.from(JSON.stringify(copy)), s = await session(url), { page } = s, lines = [];
  page.on("console", m => { if (["error", "warning"].includes(m.type()) || /import|original-media|fault|refus/i.test(m.text())) lines.push(m.text().replace(/\s+/g, " ").slice(0, 900)); });
  try {
    await s.open(); await s.newDocument();
    if (into === "emptied") { await s.click(20, 250); await page.keyboard.press("Meta+a"); await sleep(1000); await page.keyboard.press("Delete"); await s.until(x => x.length === 0, 30000); await sleep(3000); }
    await page.evaluate(() => {
      window.__said = [];
      new MutationObserver(() => {
        for (const node of document.querySelectorAll("[role=alert],[role=status]")) {
          if (node.closest("[data-semio-import-running]")) continue;
          const said = (node.innerText ?? "").replace(/\s+/g, " ").replace(/Close$/, "").trim();
          if (/copy\.json/.test(said) && !window.__said.includes(said)) window.__said.push(said);
        }
      }).observe(document.body, { subtree: true, childList: true, characterData: true });
    });
    const before = await s.count();
    const search = page.locator("#cad-play-shape").getByPlaceholder("Search entries");
    if (!await search.isVisible().catch(() => false)) await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click();
    await search.fill("port"); await sleep(600);
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), page.getByRole("button", { name: "Import CAD File" }).click()]);
    lines.length = 0; const t0 = Date.now(); await chooser.setFiles({ name: "copy.json", mimeType: "application/json", buffer });
    let said = [], current = before;
    while (Date.now() - t0 < 300000 && current < before + n && !s.logs.some(line => /actor-trapped|page crashed/.test(line))) {
      said = await page.evaluate(() => window.__said);
      if (said.some(line => /could not|failed|cannot|at most|cancelled/i.test(line))) break;
      await sleep(1000);
      current = await s.count();
    }
    said = await page.evaluate(() => window.__said);
    console.log(`${n} objects (${buffer.length} B) into ${into === "new" ? "a new" : "an emptied"} document: ${before} → ${current} after ${Math.round((Date.now() - t0) / 1000)} s | said: ${said.join(" ; ") || "nothing"}`);
    if (current !== before + n) for (const line of lines.filter(l => /typed-operation|import-failed|fault/.test(l))) console.log(`   console: ${line}`);
    if (verifyReload) {
      assert.equal(current, before + n, `Import did not bring all ${n} objects`);
      const committed = await s.snap();
      assert.equal(new Set(committed.map(item => item.id)).size, current);
      await s.reload();
      assert.ok(await s.until(now => JSON.stringify(now) === JSON.stringify(committed), 240000), "Reload did not preserve the imported document");
      console.log(`   reload preserved ${current} exact objects`);
    }
  } catch (error) {
    console.log(`${n}: NOT POSSIBLE: ${error.message.split("\n")[0].slice(0, 200)}`);
    process.exitCode = 1;
  } finally {
    await s.close();
  }
}
await close();
