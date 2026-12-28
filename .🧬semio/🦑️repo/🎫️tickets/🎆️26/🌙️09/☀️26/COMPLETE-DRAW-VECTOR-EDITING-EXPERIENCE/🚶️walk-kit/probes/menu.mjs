/** 🔬️ An imported group ungrouped by the menus, then the drawing exported as a document and imported into an emptied one with "Import Document…". */
export default async (s, { all, mod }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), say = text => console.log(`[menu] ${text}`), shot = n => s.page.screenshot({ path: `${s.folder}/${n}.png` });
  const kinds = async () => { const d = await s.doc(); await s.shut(); return `${d.layers.length} top: ${d.layers.map(l => `${l.kind}${l.children ? `[${l.children.length}]` : ""}`).join(",")}`; };
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 300"><g><rect x="20" y="20" width="100" height="80" fill="#1f77e0"/><rect x="200" y="120" width="100" height="80" fill="#e0401f"/></g></svg>`;
  const dismiss = s.page.getByText("×", { exact: true }).first(); if (await dismiss.isVisible()) await dismiss.click();
  await s.importFile("importDocument", { name: "group.svg", mimeType: "image/svg+xml", buffer: Buffer.from(svg) }); await sleep(10000); await s.shut();
  say(`imported: ${await kinds()}`);
  await (await s.panel("artifact")).locator('[role="treeitem"][id^="panel:framework.panel.artifact/"]').nth(1).click(); await sleep(2000);
  await s.page.mouse.click(...await s.at([0.5, 0.5]), { button: "right" }); await sleep(1500); await shot("context");
  const items = async () => (await s.page.getByRole("menuitem").allInnerTexts()).map(t => t.replace(/\s+/g, " "));
  let list = await items(); say(`context menu: ${list.join(", ").slice(0, 300)}`);
  if (!list.some(t => /Ungroup/i.test(t))) { const actions = s.page.getByRole("menuitem", { name: /Actions/ }).last(); if (await actions.isVisible()) { await actions.hover(); await actions.click(); await sleep(1500); list = await items(); say(`submenu: ${list.join(", ").slice(0, 400)}`); await shot("submenu"); } }
  await s.page.keyboard.press("6"); await sleep(8000); await shot("ungrouped");
  say(`after menu Actions, 6 Ungroup: ${await kinds()}; ${s.warnings.filter(w => /ungroup|refused/.test(w) && !/setCamera|noteShell/.test(w)).slice(-1).join("").slice(0, 200) || "nothing refused"}`);
  const before = await kinds();
  await s.command("importSvg", "transfer").catch(() => undefined);
  const [download] = await Promise.all([s.page.waitForEvent("download", { timeout: 60000 }), s.page.locator('[id$="exportArtifactDocument"]').first().click()]);
  const path = `${s.folder}/${download.suggestedFilename()}`; await download.saveAs(path); await s.shut();
  await s.surface.focus(); await s.page.keyboard.press(`${mod}+a`); await s.page.keyboard.press("Delete"); await sleep(4000);
  say(`emptied: ${await kinds()}`);
  await s.command("importSvg", "transfer").catch(() => undefined);
  const chooser = s.page.waitForEvent("filechooser", { timeout: 15000 }).catch(() => undefined);
  await s.page.locator('[id$="importArtifactDocument"]').first().click(); const open = await chooser;
  if (!open) say("Import Document…: no file chooser"); else { await open.setFiles(path); await sleep(12000); say(`Import Document… of ${download.suggestedFilename()}: ${await kinds()} (was ${before})`); }
  await shot("imported");
};
