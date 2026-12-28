/** 💾️ The library's "Save as file" and "Open file" in a browser with the file pickers, then "Open file" with the pickers removed: what happens, what is said. */
export default async (s, { a }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const said = async () => (await s.page.locator('[role="alert"],[role="status"]:not([data-semio-announcer]), [data-semio-document-library] p').allInnerTexts().catch(() => [])).map(t => t.replace(/\s+/g, " ").trim()).filter(t => t && !/stored in this browser|may delete|Arrow keys|only on this device|Saved in|selected/.test(t)).join(" | ").slice(0, 300);
  await s.shape(a); await sleep(3000);
  await s.page.setViewportSize({ width: 2400, height: 1000 });
  for (const panel of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${panel}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${panel}"]`).first().click();
  await s.page.getByText("File", { exact: true }).first().click(); await s.page.getByRole("menuitem", { name: /Documents in this browser/ }).first().click(); await sleep(2000);
  let downloads = 0; s.page.on("download", d => { downloads++; console.log("[files] download", d.suggestedFilename()); });
  console.log("[files] pickers", await s.page.evaluate(() => `${typeof window.showSaveFilePicker} ${typeof window.showOpenFilePicker}`));
  await s.page.locator('[data-semio-document-library] [data-semio-action="save"]').first().click(); await sleep(5000);
  console.log(`[files] Save as file: downloads ${downloads}; says ${await said()}; console ${s.warnings.filter(w => /library|Picker/.test(w)).slice(-1).join("").slice(0, 250)}`);
  await s.page.screenshot({ path: `${s.folder}/save.png` });
  await s.page.getByRole("button", { name: /^Open file$/ }).first().click(); await sleep(5000);
  console.log(`[files] Open file: says ${await said()}; console ${s.warnings.filter(w => /library|Picker/.test(w)).slice(-1).join("").slice(0, 250)}`);
  console.log("[files] from here REAL FILE PICKERS SWITCHED OFF (upload field and download link)");
  await s.page.evaluate(() => { delete window.showOpenFilePicker; delete window.showSaveFilePicker; });
  const saved = s.page.waitForEvent("download", { timeout: 15000 }).catch(() => undefined);
  await s.page.locator('[data-semio-document-library] [data-semio-action="save"]').first().click(); const file = await saved;
  if (file) { const path = `${s.folder}/${file.suggestedFilename()}`; await file.saveAs(path); const chooser = s.page.waitForEvent("filechooser", { timeout: 15000 }).catch(() => undefined); await s.page.getByRole("button", { name: /^Open file$/ }).first().click(); const open = await chooser; if (open) { await open.setFiles(path); await sleep(10000); console.log(`[files] without pickers: opened; library ${await s.page.locator("[data-semio-document-library]").count()}; says ${await said()}`); } else console.log("[files] without pickers: no chooser"); }
};
