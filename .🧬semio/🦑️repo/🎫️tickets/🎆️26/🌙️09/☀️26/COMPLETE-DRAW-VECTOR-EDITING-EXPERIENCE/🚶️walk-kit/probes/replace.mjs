/** 🔁️ Three shapes, then a small SVG comes in by Import Drawing (WAY=pick) or by a drop on the canvas (WAY=drop): is a question asked, what is left, three undos, reload, and where the old drawing still is. */
export default async (s, { mod, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), way = process.env.WAY, say = text => console.log(`[replace ${way}] ${text}`);
  const asked = []; s.page.on("dialog", async d => { asked.push(`native ${d.type()}: ${d.message()}`); await d.dismiss(); });
  const shot = name => s.page.screenshot({ path: `${s.folder}/${name}.png` });
  await s.page.setViewportSize({ width: 2400, height: 1000 });
  const fold = async () => { await s.shut(); for (const panel of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${panel}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${panel}"]`).first().click(); };
  await fold(); await sleep(3000);
  for (const x of [0.3, 0.45, 0.6]) { await s.surface.focus(); await s.page.keyboard.press("r"); await sleep(600); await s.drag([x, 0.35], [x + 0.08, 0.5]); await sleep(3000); }
  const doc = async () => { const d = await s.doc(); await fold(); return d; };
  const tell = d => `${all(d).length} layers (${all(d).map(l => l.kind).join(",") || "none"})`;
  const before = await doc(), mine = all(before).map(l => l.id);
  const held = d => mine.filter(id => all(d).some(l => l.id === id)).length;
  say(`before: ${tell(before)}`);
  const said = async () => (await s.page.locator('[role="dialog"],[role="alertdialog"],[role="alert"],[role="status"]:not([data-semio-announcer])').allInnerTexts().catch(() => [])).map(t => t.replace(/\s+/g, " ").trim()).filter(t => t && !/^(Saved in this browser|Saving…|only on this device|Nothing selected|\d+ layers?)/.test(t)).join(" | ").slice(0, 400) || "nothing";
  const svg = '<svg xmlns="http://www.w3.org/2000/svg" width="200" height="120"><ellipse cx="100" cy="60" rx="80" ry="40" fill="#e0401f"/></svg>';
  if (way === "drop") {
    const [x, y] = await s.at([0.5, 0.7]);
    await s.page.evaluate(([x, y, svg]) => { const data = new DataTransfer(); data.items.add(new File([svg], "walk.svg", { type: "image/svg+xml" })); const target = document.elementFromPoint(x, y); for (const type of ["dragenter", "dragover", "drop"]) target.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, composed: true, clientX: x, clientY: y, dataTransfer: data })); }, [x, y, svg]);
  } else {
    await s.page.getByText("File", { exact: true }).first().click(); await sleep(1000);
    const items = (await s.page.getByRole("menuitem").allInnerTexts()).map(t => t.replace(/\s+/g, " "));
    say(`File menu: ${items.join(", ").slice(0, 300)}`);
    const item = s.page.getByRole("menuitem", { name: /Import Drawing/ }).first(), file = { name: "walk.svg", mimeType: "image/svg+xml", buffer: Buffer.from(svg) };
    if (await item.count()) { const chooser = s.page.waitForEvent("filechooser", { timeout: 20000 }); await item.click(); await (await chooser).setFiles(file); }
    else { await s.page.keyboard.press("Escape"); say("no Import Drawing in the File menu; using the command"); await s.importFile("importDocument", file); }
  }
  await sleep(2000); await shot("1-just-after"); say(`2 s after the file: asked ${asked.join(" / ") || "no native dialog"}; on screen: ${await said()}`);
  await sleep(8000); await fold(); await shot("2-after");
  const after = await doc(); say(`10 s after: ${tell(after)}, ${held(after)} of 3 old shapes; asked ${asked.join(" / ") || "no native dialog"}; on screen: ${await said()}`);
  if (process.env.NOUNDO) {
    await s.page.reload({ waitUntil: "domcontentloaded" }); await s.ready(); await sleep(15000); await fold(); await shot("3-reloaded-no-undo");
    const loaded = await doc(); say(`reload right after the import: ${tell(loaded)}, ${held(loaded)} of 3 old shapes`);
    for (let u = 1; u <= 3; u++) { await s.surface.focus(); await s.page.keyboard.press(`${mod}+z`); await sleep(5000); const d = await doc(); say(`undo ${u} after reload: ${tell(d)}, ${held(d)} of 3 old shapes`); }
    await shot("4-undone-after-reload"); return;
  }
  for (let u = 1; u <= 3; u++) { await s.surface.focus(); await s.page.keyboard.press(`${mod}+z`); await sleep(4000); const d = await doc(); say(`undo ${u}: ${tell(d)}, ${held(d)} of 3 old shapes`); }
  await shot("3-undone");
  await s.page.reload({ waitUntil: "domcontentloaded" });
  try { await s.ready(); await sleep(15000); await fold(); await shot("4-reloaded"); const d = await doc(); say(`after reload: ${tell(d)}, ${held(d)} of 3 old shapes`); }
  catch (error) { say(`after reload: ${error.message.split("\n")[0].slice(0, 150)}`); await shot("4-reload-failed"); }
  try {
    await s.page.getByText("File", { exact: true }).first().click(); await sleep(1000);
    say(`File menu after reload: ${(await s.page.getByRole("menuitem").allInnerTexts()).map(t => t.replace(/\s+/g, " ")).join(", ").slice(0, 300)}`);
    await s.page.getByRole("menuitem", { name: /Documents in this browser/ }).first().click(); await sleep(3000); await shot("5-library");
    say(`Documents in this browser: ${(await s.page.locator("[data-semio-document-library]").first().innerText()).replace(/\s+/g, " ").slice(0, 600)}`);
  } catch (error) { say(`no library: ${error.message.split("\n")[0].slice(0, 150)}`); }
  say(`console: ${[...new Set([...s.consoleErrors, ...s.warnings].filter(w => !/setCamera|linear memory/.test(w)).map(w => w.replace(/^\d+s /, "").slice(0, 200)))].slice(0, 4).join(" || ") || "quiet"}`);
};
