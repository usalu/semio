/** 🌳️ Opens the imported SVG group and verifies its virtualized child roster. */
export async function waitImportedSvgTree(page,count,timeout=120000){
 if(!Number.isSafeInteger(count)||count<1)throw Error("Positive imported SVG child count required");
 const panel=page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.artifact"]').first();
 if(!await panel.isVisible())await page.locator('button[id="framework.panel.artifact"]').first().click({timeout:15000});
 await panel.waitFor({state:"visible",timeout:15000});
 const root=panel.locator('[role="treeitem"][id="panel:framework.panel.artifact/drawing-play-layers␟svg"]').first();
 await root.waitFor({state:"visible",timeout});
 if(await root.getAttribute("aria-expanded")!=="true")await root.locator('button[aria-expanded="false"]').first().click({timeout:15000});
 await page.waitForFunction(expected=>{
  const panel=document.querySelector('[data-slot="panel"][id="framework.panelTab.framework.panel.artifact"]');
  const root=panel?.querySelector('[role="treeitem"][id="panel:framework.panel.artifact/drawing-play-layers␟svg"]');
  const window=panel?.querySelector('[data-tree-window-key="svg"][data-tree-window-total]');
  const child=panel?.querySelector('[role="treeitem"][id^="panel:framework.panel.artifact/"][id$="/svg.0"]');
  return root?.getAttribute("aria-expanded")==="true"&&window?.getAttribute("data-tree-window-total")===String(expected)&&child?.getAttribute("aria-setsize")===String(expected);
 },count,{timeout});
 return {panel,root,child:panel.locator('[role="treeitem"][id^="panel:framework.panel.artifact/"][id$="/svg.0"]').first()};
}

/** 🧾️ Captures whether the exact selected SVG reached the worker and replaced the editable tree. */
export async function uploadSvgAndWaitForTree(page, chooser, file, count, record) {
 const started = await page.evaluate(() => { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS_HOP_TRACE", "1"); globalThis.dispatchEvent(new Event("semio-runtime-diagnostics-changed")); return performance.now(); });
 let selected = [];
 try {
  await chooser.setFiles(file);
  selected = await chooser.element().evaluate(input => [...input.files].map(({name,size}) => ({name,size}))).catch(() => []);
  return await waitImportedSvgTree(page, count);
 } finally {
  const observation = await page.evaluate(since => {
   const measures = performance.getEntriesByType("measure").filter(entry => entry.startTime >= since);
   const root = document.querySelector('[role="treeitem"][id="panel:framework.panel.artifact/drawing-play-layers␟svg"]');
   const window = document.querySelector('[data-tree-window-key="svg"][data-tree-window-total]');
   const commands = measures.filter(entry => entry.name === "semio.hop.encode" && entry.detail?.actionId === "importDocument");
   const guest = measures.filter(entry => entry.name === "semio.hop.worker.guest" && entry.detail?.actorId?.startsWith("draw#"));
   return {
    expanded: root?.getAttribute("aria-expanded") ?? null,
    logicalCount: window?.getAttribute("data-tree-window-total") ?? null,
    encodedCommands: commands.length,
    guestTurns: guest.length,
    commandPageBytes: guest.reduce((total, entry) => total + (entry.detail.commandPageBytes ?? 0), 0),
    committedFrames: measures.filter(entry => entry.name === "semio.hop.commit").length,
   };
  }, started).catch(() => null);
  record({count, file: file.name, size: file.buffer.byteLength, selected, observation});
 }
}
