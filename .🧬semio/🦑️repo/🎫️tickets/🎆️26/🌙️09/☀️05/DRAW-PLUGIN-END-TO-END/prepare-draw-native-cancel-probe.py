from pathlib import Path
src = Path(__file__).parent
before = (src / "probe-svg-export-cancel-2026-12-12.mjs").read_text()
assert "const report=" in before and "const observe=async" in before
setup = before[:before.index(" const observe=async")]
setup = setup.replace("an ordinary Draw SVG export and cancels only its identified visible owner", "an ordinary Draw SVG export and uses its native operation cancellation control")
setup = setup.replace('url.searchParams.set("lang","en");', 'const locale=process.argv[5];assert(["en","de"].includes(locale));url.searchParams.set("lang",locale);')
setup = setup.replace('assert.equal(report.receipt,"b2f84991e90131692cd80a90802ef6f62b04ebcc0a2d40bdd5a4b65c8aa7ed8a")', 'assert.match(process.argv[4]??"",/^[a-f0-9]{64}$/);assert.equal(report.receipt,process.argv[4])')
setup = setup.replace('newPage({locale:"en",','newPage({locale,')
setup = setup.replace("try{\n const page=await browser.newPage(", "let page;\ntry{\n page=await browser.newPage(")
setup = setup.replace(r'(/(\d+) layers? ·/)',r'(/(\d+) (?:layers?|Ebenen?) ·/)')
setup = setup.replace('name:"Blank Drawing"', 'name:locale==="de"?"Leere Zeichnung":"Blank Drawing"')
setup = setup.replace('name:"Image"', 'name:locale==="de"?"Bild":"Image"')
body = r'''
 const running = async () => page.evaluate(() => Array.from(document.querySelectorAll('button[id$=".cancel"]')).flatMap(button => {
   const match = /framework\.operation\.([0-9a-f]{16})\.cancel$/u.exec(button.id);
   if (!match || !button.getClientRects().length) return [];
   const key = button.id.slice(0, -".cancel".length);
   const group = document.getElementById(key) ?? button.closest("[aria-label]");
   if (!group || group === button) return [];
   const bar = group.querySelector('[role="progressbar"]');
   return [{ key, id: button.id, operation: match[1], label: group.getAttribute("aria-label") ?? "", status: group.textContent?.trim() ?? "", progress: bar?.getAttribute("aria-valuenow") ?? null, enabled: !button.disabled }];
 }));
 const mountLayers = async () => {
   const panel = page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.artifact"]').first();
   if (!await panel.isVisible()) await page.locator('button[id="framework.panel.artifact"]').first().click({ timeout: 15000 });
   await panel.waitFor({ state: "visible", timeout: 15000 });
 };
 await mountLayers();
 const prior = new Set((await running()).map(row => row.id));
 if (!await form.execute.isVisible()) {
   const resumed = await openCommandForm(page, "exportDocument");
   await resumed.arg("format").click();
   await page.getByRole("option", { name: "SVG", exact: true }).click();
 }
 const title = locale === "de" ? "Zeichnung exportieren" : "Export Drawing";
 const localCancel = locale === "de" ? "Abbrechen" : "Cancel";
 report.exportStarted = Date.now();
 await form.execute.click({ timeout: 15000 });
 await mountLayers();
 report.layersPanelMounted = true;
 const deadline = Date.now() + 30000;
 let owner;
 let initial;
 while (Date.now() < deadline && report.downloads.length === 0) {
   const matching = (await running()).filter(row => !prior.has(row.id) && row.label === title);
   assert(matching.length < 2, "Two new matching export owners");
   if (matching.length) {
     const next = matching[0];
     report.observations.push(next);
     initial ??= next;
     assert.equal(next.id, initial.id, "Running task was replaced before cancellation");
     if (next.enabled && ((next.progress !== null && next.progress !== initial.progress) || next.status !== initial.status)) {
       owner = next;
       break;
     }
   }
   await page.waitForTimeout(200);
 }
 assert(owner, "No unique native export control with changing progress");
 report.owner = owner;
 const button = page.getByRole("button", { name: localCancel, exact: true }).and(page.locator('[id="' + owner.id + '"]'));
 assert.equal(await button.count(), 1);
 await button.click({ timeout: 5000 });
 report.cancelAt = Date.now();
 await page.locator('[id="' + owner.id + '"]').waitFor({ state: "detached", timeout: 30000 });
 report.retiredAt = Date.now();
 assert.equal(report.downloads.length, 0, "Cancelled export downloaded before terminal removal");
 await show();
 assert.equal(await layers(), 1, "Cancellation disturbed the drawing");
 const create = await openCommandForm(page, "addLayer");
 await create.arg("kind").click();
 await page.getByRole("option", { name: locale === "de" ? "Rechteck" : "Rectangle", exact: true }).click({ timeout: 10000 });
 await create.execute.click({ timeout: 10000 });
 const editLimit = Date.now() + 10000;
 while (Date.now() < editLimit && await layers() !== 2) await page.waitForTimeout(150);
 assert.equal(await layers(), 2, "A new shape did not publish after export cancellation");
 report.responsiveLayers = 2;
 const positiveBound = Number(process.env.DRAW_EXPORT_CANCEL_FOLLOWUP_MS ?? 170000);
 assert(Number.isSafeInteger(positiveBound) && positiveBound >= 10000);
 const elapsed = Math.max(10000, report.exportStarted + positiveBound - Date.now());
 const late = await page.waitForEvent("download", { timeout: elapsed }).catch(error => {
   if (error.name !== "TimeoutError") throw error;
   return null;
 });
 assert.equal(late, null, "Cancelled export delivered a late download");
 assert.equal(report.downloads.length, 0);
 assert.equal(report.errors.length, 0);
 report.outcome = "cancelled-exact-operation";
 await page.screenshot({ path: join(out, "state.png") });
} catch(error) {
 report.failure = String(error);
 report.outcome = "failed";
 await page?.screenshot({ path: join(out, "state.png") }).catch(() => undefined);
 throw error;
} finally {
 save();
 await browser.close();
}
'''
with (src / "probe-svg-native-operation-cancel-2026-12-12.mjs").open("x") as f: f.write(setup+body)
