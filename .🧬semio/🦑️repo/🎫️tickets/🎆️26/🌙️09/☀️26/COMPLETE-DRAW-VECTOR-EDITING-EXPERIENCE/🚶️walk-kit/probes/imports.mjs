/** 📥️ WAY=dxf|pdf|picture|open|nested: one way a file gets in, what arrives, what is said, and whether the drawing still answers 30 s later. */
export default async (s, { a, mod, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), way = process.env.WAY;
  const say = text => console.log(`[import ${way}] ${text}`), shot = name => s.page.screenshot({ path: `${s.folder}/${way}-${name}.png` });
  const doc = async () => { const d = await s.doc(); await s.shut(); return d; };
  const kinds = d => { const list = all(d); return `${d.layers.length} top, ${list.length} in all: ${[...new Set(list.map(l => l.kind))].join(",")}`; };
  const said = async () => (await s.page.locator('[role="alert"],[role="status"]:not([data-semio-announcer]),[role="dialog"]').allInnerTexts().catch(() => [])).map(t => t.replace(/\s+/g, " ").trim()).filter(t => t && !/^(Saved in this browser|Saving…|only on this device|Nothing selected|.* selected)$/.test(t)).join(" | ").slice(0, 300);
  const id = await s.shape(a);
  const lines = (...groups) => groups.join("\n") + "\n";
  let file;
  if (way === "dxf") file = { name: "walk.dxf", mimeType: "image/vnd.dxf", buffer: Buffer.from(lines(0, "SECTION", 2, "ENTITIES", 0, "LINE", 8, 0, 10, 0, 20, 0, 11, 100, 21, 80, 0, "CIRCLE", 8, 0, 10, 50, 20, 40, 40, 20, 0, "ENDSEC", 0, "EOF")) };
  if (way === "pdf") { await s.field("fillColor.input", "#1f77e0").catch(() => undefined); file = { name: "walk.pdf", mimeType: "application/pdf", buffer: await s.download("PDF", "walk.pdf") }; await s.shut(); }
  if (way === "nested") {
    const d = await doc(), leaf = d.layers[0];
    let layer = leaf;
    for (let depth = Number(process.env.DEPTH ?? 65); depth >= 1; depth--) layer = { ...structuredClone({ ...leaf, rect: undefined }), kind: "group", id: `walk-group-${depth}`, name: `G${depth}`, shapeKind: undefined, transform: { x: 0, y: 0, scaleX: 1, scaleY: 1, shear: 0, rotation: 0 }, children: [layer] };
    file = { name: "nested.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify({ ...d, layers: [layer] })) };
  }
  if (way === "picture") file = { name: "walk.png", mimeType: "image/png", buffer: Buffer.from(await s.page.evaluate(() => { const c = document.createElement("canvas"); c.width = 40; c.height = 30; const g = c.getContext("2d"); g.fillStyle = "#e0401f"; g.fillRect(0, 0, 40, 30); return c.toDataURL("image/png").split(",")[1]; }), "base64") };
  const before = await doc();
  say(`before: ${kinds(before)}`);
  const started = Date.now();
  if (way === "open") {
    const row = await s.command("exportArtifactDocument", "transfer").catch(() => undefined);
    const [download] = await Promise.all([s.page.waitForEvent("download", { timeout: 30000 }), row ? row.click() : s.page.getByText("Export Document", { exact: true }).first().click()]);
    const path = `${s.folder}/saved.semio`; await download.saveAs(path); await s.shut();
    await s.page.setViewportSize({ width: 2400, height: 1000 });
    for (const name of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${name}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${name}"]`).first().click();
    await s.page.getByText("File", { exact: true }).first().click();
    say(`File menu: ${(await s.page.getByRole("menuitem").allInnerTexts()).map(t => t.replace(/\s+/g, " ")).join(", ").slice(0, 300)}`);
    const [chooser] = await Promise.all([s.page.waitForEvent("filechooser", { timeout: 15000 }), s.page.getByRole("menuitem", { name: /Open file/ }).first().click()]);
    await chooser.setFiles(path);
  } else if (way === "picture") {
    const form = await s.form("addLayer", "document");
    await form.arg("kind").click(); await s.page.getByRole("option", { name: s.term("kind_image"), exact: true }).click();
    const [chooser] = await Promise.all([s.page.waitForEvent("filechooser", { timeout: 15000 }), form.execute.click()]);
    await chooser.setFiles(file);
  } else await s.importFile("importDocument", file);
  await sleep(6000); await s.shut(); await shot("after");
  say(`said: ${await said()}`);
  try { say(`after ${Math.round((Date.now() - started) / 1000)} s: ${kinds(await doc())}`); } catch (error) { say(`no export after the import: ${error.message.split("\n")[0].slice(0, 100)}`); }
  await sleep(30000);
  try { await s.tool("shapeEllipse", "o"); await s.drag([0.6, 0.6], [0.7, 0.72]); await sleep(3000); say(`30 s later, one ellipse drawn: ${kinds(await doc())}`); } catch (error) { say(`30 s later the drawing does not answer: ${error.message.split("\n")[0].slice(0, 120)}`); }
  await shot("later");
  say(`console: ${s.warnings.filter(w => /refused|stalled|unconfirmed|trapped/.test(w) && !/setCamera|noteShellCommand refused: not-applied/.test(w)).slice(-3).join(" || ").slice(0, 400) || "quiet"}`);
};
