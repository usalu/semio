/** 🏁️ The proof-of-concept round, WAY=drawing|scribble|brush|nearfull|smoothing: each ends with a reload that must bring the drawing back complete. */
export default async (s, { mod, all, fixture }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), way = process.env.WAY, t0 = Date.now();
  const say = text => console.log(`[${way} ${Math.round((Date.now() - t0) / 1000)}s] ${text}`), shot = name => s.page.screenshot({ path: `${s.folder}/${name}.png` });
  const { writeFileSync, readFileSync } = await import("node:fs");
  const cdp = await s.page.context().newCDPSession(s.page);
  let seed = 3; const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
  const heard = new Set(), sentences = async () => [...await s.page.locator('[role="alert"],[role="status"]:not([data-semio-announcer]),[role="dialog"],[role="alertdialog"]').allInnerTexts().catch(() => []), ...await s.page.getByText(/reached the limit|nearly full|almost full|Grenze dieser|fast voll|bald voll|did not answer|hat nicht geantwortet|seems stuck|hängt/i).locator('xpath=..').allInnerTexts().catch(() => [])].map(t => t.replace(/\s+/g, " ").trim()).filter(t => t && !/^(Saved in this browser|Saving…|only on this device|Nothing selected|.* selected)$/.test(t));
  const listen = async () => { const fresh = []; for (const t of await sentences()) if (!heard.has(t)) { heard.add(t); fresh.push(t); say(`says: ${t.slice(0, 220)}`); } return fresh; };
  const status = s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const count = async () => { if (!await status.isVisible()) await s.page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); return Number((await status.textContent()).match(/(\d+) (?:layers?|Ebenen?)/)?.[1] ?? 0); };
  const saved = () => s.page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible", timeout: 60000 }).catch(() => say("never says saved"));
  const draw = async (points, pace = 16) => {
    await fold();
    const box = await s.canvas.boundingBox(), send = (type, p, buttons) => cdp.send("Input.dispatchMouseEvent", { type, x: box.x + box.width * p[0], y: box.y + box.height * p[1], button: "left", buttons, clickCount: 1 });
    await send("mouseMoved", points[0], 0); await send("mousePressed", points[0], 1);
    const began = Date.now();
    for (let i = 1; i < points.length; i++) { void send("mouseMoved", points[i], 1).catch(() => undefined); await sleep(Math.max(0, began + i * pace - Date.now())); }
    await send("mouseReleased", points.at(-1), 0); await sleep(250);
  };
  const curve = (x0, y0, w, h, n, k) => Array.from({ length: n }, (_, i) => { const t = i / (n - 1); return [x0 + w * t + 0.008 * Math.sin(t * k * 9), y0 + h * Math.sin(t * k * Math.PI)]; });
  const tool = async key => { await s.surface.focus(); await s.page.keyboard.press(key); await sleep(300); };
  const full = () => [...heard].find(t => /full|voll|reached the limit|Grenze dieser/i.test(t) && !/near|almost|bald|fast/i.test(t));
  const document_ = async () => { try { const d = await s.doc(); return d; } catch (error) { say(`no JSON export: ${error.message.split("\n")[0].slice(0, 90)}`); return undefined; } };
  const reload = async (label) => {
    await saved(); await sleep(2000);
    const layers = await count(), before = await document_(); await s.shut();
    const size = await s.page.evaluate(async () => { const db = await new Promise(d => { const r = indexedDB.open("semio-local-documents"); r.onsuccess = () => d(r.result); }); const heads = await new Promise(d => { const r = db.transaction("heads").objectStore("heads").getAll(); r.onsuccess = () => d(r.result); }); db.close(); return Math.max(0, ...heads.map(h => h.bytes ?? 0)); });
    await shot(`${label}-before`);
    const began = Date.now();
    await s.page.reload({ waitUntil: "domcontentloaded" });
    try { await s.ready(); const ready = Date.now() - began; await sleep(10000); await listen(); const now = await count(), after = await document_(); await s.shut();
      say(`RESULT reload ${label}: ${layers} layers, ${Math.round(size / 1024)} KB stored; ready after ${ready} ms with ${now} layers, ${before && after ? (JSON.stringify(before.layers) === JSON.stringify(after.layers) ? "identical" : "DIFFERENT") : "not compared"}`);
    } catch (error) { say(`RESULT reload ${label} FAILED (${layers} layers, ${Math.round(size / 1024)} KB stored): ${error.message.split("\n")[0].slice(0, 150)} | ${(await s.page.locator("body").innerText()).replace(/\s+/g, " ").slice(0, 300)}`); }
    await shot(`${label}-after`);
  };
  const strokes = async (key, limit, make, label) => {
    let held = await count(), lost = [], refused = 0, row = 0;
    for (let i = 1; i <= limit; i++) {
      await tool(key);
      await draw(make(i)); await sleep(200);
      await saved();
      const now = await count(), fresh = await listen();
      if (now > held) { held = now; row = 0; } else { lost.push(i); row++; refused = fresh.length || full() ? refused + 1 : refused; if (row <= 3) say(`${label} ${i} left no layer; console: ${s.warnings.filter(w => !/setCamera|not-calm/.test(w)).slice(-3).join(" || ").slice(0, 500) || "quiet"}`); }
      if (row === 8) { say(`STOPPED taking strokes: 8 in a row left no layer at ${label} ${i}; on screen: ${(await sentences()).join(" | ").slice(0, 300) || "no sentence"}`); await shot(`${label}-stopped`); break; }
      if (i % 10 === 0) say(`${label} ${i}: ${held} layers, ${lost.length} without a layer`);
      if (await s.page.getByText(/Plugin Recovery|Plugin-Wiederherstellung/).isVisible()) { say(`STOPPED: Plugin Recovery at ${label} ${i}`); await shot("stopped"); break; }
      if (full()) { await shot(`${label}-full`); break; }
    }
    say(`${label}: ${held} layers; strokes without a layer: ${lost.join(",") || "none"}; full sentence: ${full() ?? "none"}`);
    return held;
  };
  const scribble = () => { const n = 400 + Math.floor(random() * 400), x = 0.3 + random() * 0.1, y = 0.25 + random() * 0.1, a = 5 + random() * 9, b = 7 + random() * 11; return Array.from({ length: n }, (_, i) => { const t = i / n; const corner = Math.floor(t * 23) % 2 ? 0.02 : 0; return [x + 0.06 * Math.sin(t * a * 2 * Math.PI) + 0.03 * Math.sin(t * 29) + corner, y + 0.08 * Math.cos(t * b * 2 * Math.PI) + 0.02 * Math.cos(t * 41)]; }); };
  await s.page.setViewportSize({ width: 1600, height: 1000 });
  const fold = async () => { for (const panel of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${panel}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${panel}"]`).first().click(); };
  await fold();

  if (way === "drawing") {
    await strokes("b", 40, i => curve(0.2 + (i % 8) * 0.07, 0.12 + Math.floor(i / 8) * 0.07, 0.05, 0.025, 60 + (i % 5) * 20, 1 + (i % 3)), "pencil");
    await reload("strokes");
    await fold();
    const before = await count(), boxes = [];
    for (let i = 0; i < 10; i++) { const x = 0.22 + (i % 5) * 0.1, y = 0.55 + Math.floor(i / 5) * 0.14; await tool(["r", "o"][i % 2]); await s.drag([x, y], [x + 0.06, y + 0.09]); boxes.push([x + 0.03, y + 0.045]); }
    say(`10 shapes: ${await count() - before} new layers`);
    await tool("v");
    for (let i = 0; i < 20; i++) { const n = i % 10, [x, y] = boxes[n], to = [x + (i < 10 ? 0.012 : -0.008), y + 0.012]; await s.click([x, y]); await s.drag([x, y], to); boxes[n] = to; }
    say(`20 moves done`); await listen();
    const colours = ["#e0401f", "#1f77e0", "#2ca02c", "#9467bd", "#ff7f0e", "#8c564b", "#d62728", "#17becf", "#bcbd22", "#7f7f7f"];
    for (let i = 0; i < 10; i++) { await s.click(boxes[i]); await s.field("fillColor.input", colours[i]).then(fold).catch(error => say(`colour ${i + 1}: ${error.message.slice(0, 80)}`)); await sleep(1200); }
    { const d = await document_(); await s.shut(); say(`10 colours: ${d ? colours.filter(hex => all(d).some(l => l.attributes?.fill?.color && [1, 3, 5].every((o, c) => Math.abs(l.attributes.fill.color[c] - parseInt(hex.slice(o, o + 2), 16) / 255) < 0.01))).length : "?"} of 10 arrived`); }
    for (let i = 1; i <= 5; i++) { await tool("t"); await s.click([0.72, 0.18 + i * 0.09]); await s.editorOpen().catch(() => say(`text ${i}: no editor`)); await s.page.keyboard.type(`Notiz ${i}: Grüße aus Zürich`, { delay: 60 }); await s.page.keyboard.press("Escape"); await sleep(1000); }
    { const d = await document_(); await s.shut(); say(`5 texts: ${d ? all(d).filter(l => l.kind === "text").map(l => l.content).join(" | ") : "?"}`); }
    await tool("v"); await s.click(boxes[0]); await s.click(boxes[1], { modifiers: ["Shift"] }); await tool(`${mod}+g`); await sleep(1500);
    { const d = await document_(); await s.shut(); say(`group: ${d ? all(d).filter(l => l.kind === "group").length : "?"}`); }
    const one = await document_(); await s.shut();
    for (let i = 0; i < 3; i++) { await tool(`${mod}+z`); await sleep(1200); }
    for (let i = 0; i < 3; i++) { await tool(`${mod}+Shift+z`); await sleep(1200); }
    const two = await document_(); await s.shut();
    say(`3 undo + 3 redo: ${one && two && JSON.stringify(one.layers) === JSON.stringify(two.layers) ? "identical" : "DIFFERENT"}`);
    try { const svg = await s.download("SVG", "one.svg"); await s.shut(); say(`SVG ${svg.length} bytes, ${(svg.toString().match(/<(path|rect|ellipse|text)\b/g) ?? []).length} shapes`); } catch (error) { say(`SVG export failed: ${error.message.slice(0, 120)}`); }
    await listen();
    let file;
    try { await s.command("importSvg", "transfer").catch(() => undefined); const row = s.page.locator('[id$="exportArtifactDocument"]').first(); const [download] = await Promise.all([s.page.waitForEvent("download", { timeout: 60000 }), row.click()]); file = `${s.folder}/${download.suggestedFilename()}`; await download.saveAs(file); await s.shut(); say(`document export ${readFileSync(file).length} bytes`); } catch (error) { say(`document export failed: ${error.message.slice(0, 120)}`); }
    await reload("drawing");
    if (file) {
      const here = await document_(); await s.shut();
      await s.page.setViewportSize({ width: 2400, height: 1000 });
      const menu = async name => { for (const panel of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${panel}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${panel}"]`).first().click(); await s.page.getByText("File", { exact: true }).first().click(); await s.page.getByRole("menuitem", { name }).first().click(); };
      try { await menu(/New document/); await sleep(8000); const [chooser] = await Promise.all([s.page.waitForEvent("filechooser", { timeout: 30000 }), menu(/Open file/)]); await chooser.setFiles(file); await sleep(10000); await s.ready(); await listen();
        const there = await document_(); await s.shut(); say(`RESULT import into a new drawing: ${there ? there.layers.length : "?"} top layers (was ${here?.layers.length}), ${there && here && JSON.stringify(there.layers) === JSON.stringify(here.layers) ? "identical" : "DIFFERENT"}`);
        await reload("imported");
      } catch (error) { say(`RESULT import failed: ${error.message.split("\n")[0].slice(0, 160)}`); await shot("import-failed"); }
    }
  } else if (way === "scribble") {
    await strokes("b", 300, scribble, "scribble");
    await reload("scribble");
    await strokes("b", 3, scribble, "after-reload stroke");
    await reload("scribble-again");
  } else if (way === "brush") {
    await strokes("k", 300, i => curve(0.2 + random() * 0.4, 0.15 + random() * 0.6, 0.15 + random() * 0.15, 0.03 + random() * 0.08, 200 + Math.floor(random() * 200), 2 + random() * 3), "brush");
    await reload("brush");
  } else if (way === "nearfull") {
    for (let i = 1; i <= Number(process.env.NEAR ?? 6) && !full(); i++) { await tool("b"); await draw(scribble()); await saved(); await listen(); }
    say(`near full: ${await count()} layers; heard ${[...heard].join(" | ").slice(0, 300) || "nothing"}`);
    await shot("near");
    const rects = n => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">${Array.from({ length: n }, (_, i) => `<rect x="${(i % 25) * 40}" y="${Math.floor(i / 25) * 40}" width="30" height="30" fill="#1f77e0" stroke="#000000" stroke-width="1"/>`).join("")}</svg>`;
    let n = 100; while (rects(n).length < 40000) n += 20;
    const svg = rects(n); say(`importing ${svg.length} bytes, ${n} rectangles`);
    const was = await count();
    try { await s.importFile("importDocument", { name: "forty.svg", mimeType: "image/svg+xml", buffer: Buffer.from(svg) }); await sleep(20000); await s.shut(); await listen(); say(`after SVG import: ${was} -> ${await count()} layers`); } catch (error) { say(`SVG import: ${error.message.split("\n")[0].slice(0, 160)}`); }
    await reload("after-import");
    const held = await count();
    await s.page.evaluate(text => navigator.clipboard.writeText(text), rects(100));
    await s.surface.focus(); await s.page.keyboard.press(`${mod}+v`); await sleep(20000); await listen();
    say(`after pasting 100 shapes: ${held} -> ${await count()} layers`);
    await reload("after-paste");
  } else {
    await tool("b");
    const loop = (x, y, w, h, n, f) => Array.from({ length: n }, (_, i) => { const t = i / (n - 1); return f(t, x, y, w, h); });
    for (let letter = 0; letter < 8; letter++) { await tool("b"); await draw(loop(0.22 + letter * 0.022, 0.2, 0.018, 0.02, 50, (t, x, y, w, h) => [x + w * t + 0.006 * Math.sin(t * 2 * Math.PI * (1 + letter % 3)), y + h * Math.cos(t * 2 * Math.PI * (1 + letter % 2))])); }
    await tool("b");
    const corners = Array.from({ length: 6 }, (_, i) => { const a = -Math.PI / 2 + i * 4 * Math.PI / 5; return [0.3 + 0.07 * Math.cos(a), 0.52 + 0.12 * Math.sin(a)]; });
    await draw(corners.slice(1).flatMap((to, i) => Array.from({ length: 30 }, (_, j) => [corners[i][0] + (to[0] - corners[i][0]) * j / 29, corners[i][1] + (to[1] - corners[i][1]) * j / 29])));
    await tool("b");
    await draw(loop(0.55, 0.45, 0, 0, 500, (t, x, y) => [x + (0.005 + 0.07 * t) * Math.cos(t * 16 * Math.PI) * 0.6, y + (0.005 + 0.07 * t) * Math.sin(t * 16 * Math.PI)]));
    await saved(); await sleep(3000); await s.tool("selectDirect", "v"); await s.key("Escape"); await sleep(2000);
    await shot("smoothing");
    const d = await document_(); await s.shut(); say(`segments per stroke ${d ? d.layers.map(l => l.segments?.length).join(",") : "?"}`);
    await reload("smoothing");
  }
  say(`heard: ${[...heard].join(" || ").slice(0, 900)}`);
  say(`console: ${[...s.consoleErrors, ...s.warnings].filter(w => /trapped|memory|unconfirmed|stalled|refused|capacity/i.test(w) && !/setCamera|noteShellCommand refused: not-applied/.test(w)).slice(-4).join(" || ").slice(0, 700) || "quiet"}`);
};
