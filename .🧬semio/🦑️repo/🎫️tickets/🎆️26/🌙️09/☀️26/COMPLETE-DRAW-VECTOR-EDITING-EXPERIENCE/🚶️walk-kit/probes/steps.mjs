/** 🔬️ Boot, blank, export, then one WAY of bringing a file in, with the plugin's health after every step. */
export default async (s, { fixture }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), way = process.env.WAY, t0 = Date.now();
  let seen = 0;
  const step = async name => {
    const stopped = await s.page.getByText(/Plugin Recovery|Plugin-Wiederherstellung/).isVisible().catch(() => false);
    const fresh = s.consoleErrors.slice(seen).filter(e => !/404/.test(e)); seen = s.consoleErrors.length;
    const rows = await s.page.locator('[role="treeitem"][id^="panel:framework.panel.artifact/"]').count();
    console.log(`[${way}] +${Date.now() - t0}ms ${name}: stopped=${stopped} rows=${rows} errors=${fresh.length} ${fresh.slice(0, 2).map(e => e.slice(0, 260)).join(" || ")}`);
    console.log(`[${way}] banners: ${(await s.page.locator('[role="alert"],[role="status"]').allInnerTexts().catch(() => [])).map(t => t.replace(/\s+/g, " ")).filter(Boolean).join(" | ").slice(0, 300)}`);
    await s.page.screenshot({ path: `${s.folder}/${way}-${name}.png` });
    return stopped;
  };
  await step("ready");
  await s.blank(); await sleep(3000); await step("blank");
  const b64 = await s.page.evaluate(() => { const c = document.createElement("canvas"); c.width = 40; c.height = 30; const g = c.getContext("2d"); g.fillStyle = "#e0401f"; g.fillRect(0, 0, 40, 30); return c.toDataURL("image/png").split(",")[1]; });
  const png = { name: "journey.png", mimeType: "image/png", buffer: Buffer.from(b64, "base64") };
  const choose = file => s.page.waitForEvent("filechooser", { timeout: 20000 }).then(async c => { console.log(`[${way}] file picker opened accept=${await c.element().getAttribute("accept")}`); await c.setFiles(file); }, () => console.log(`[${way}] no file picker within 20 s`));
  if (way === "command") {
    const form = await s.form("addLayer", "document"); await step("form");
    await form.arg("kind").click();
    await s.page.getByRole("option", { name: s.term("kind_image"), exact: true }).click();
    const waiting = choose(png); await form.execute.click(); await waiting;
  } else if (way === "drop") {
    console.log(`[${way}] drop`, JSON.stringify(await s.surface.evaluate((host, b64) => {
      const canvas = host.querySelector("canvas"), r = canvas.getBoundingClientRect(), bytes = Uint8Array.from(atob(b64), c => c.charCodeAt(0));
      const data = new DataTransfer(); data.items.add(new File([bytes], "journey.png", { type: "image/png" }));
      return Object.fromEntries(["dragenter", "dragover", "drop"].map(type => [type + "Prevented", !canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, clientX: r.x + r.width * 0.4, clientY: r.y + r.height * 0.4, dataTransfer: data }))]));
    }, b64)));
  } else if (way === "paste") {
    await s.page.evaluate(async b64 => { const bytes = Uint8Array.from(atob(b64), c => c.charCodeAt(0)); await navigator.clipboard.write([new ClipboardItem({ "image/png": new Blob([bytes], { type: "image/png" }) })]); }, b64);
    await s.key("Meta+v");
  } else {
    const tab = s.page.locator('[id="command.category.transfer"]');
    if (!await tab.isVisible()) await s.page.getByRole("button", { name: /^(Command|Befehl)/ }).first().click();
    await tab.click(); await sleep(1500);
            const row = s.page.locator(`[id="command.app.draw.s.draw.drawing@1/*#editor.${way === "svg" ? "importSvg" : way === "importimage" ? "importImage" : "importArtifactDocument"}"]`).first();
    const waiting = choose(way === "svg" ? { name: "journey.svg", mimeType: "image/svg+xml", buffer: Buffer.from(fixture.svg) } : png);
    await row.click({ timeout: 10000 }); await waiting;
  }
  for (const [name, ms] of process.env.LONG ? [["after3s", 3000], ["after100s", 97000], ["after200s", 100000]] : [["after3s", 3000], ["after12s", 9000]]) { await sleep(ms); if (await step(name)) break; }
  try { const d = await s.doc(); console.log(`[${way}] exported: layers ${d.layers.map(l => l.kind).join(",")} assets ${Object.keys(d.assets ?? {}).length}`); }

  catch (error) { console.log(`[${way}] export failed: ${String(error.message).split("\n")[0]}`); }
  await step("end");
};
