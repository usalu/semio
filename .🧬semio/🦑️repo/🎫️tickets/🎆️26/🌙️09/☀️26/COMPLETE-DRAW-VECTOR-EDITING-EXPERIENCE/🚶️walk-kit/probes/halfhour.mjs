/** 🖌️ A drawing as a person makes it in half an hour: 60, 120, 250 curved pencil and brush strokes with some text and colour; after each block the stored size, a reload, the time until it shows and whether it is the same. */
export default async (s, { all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const say = text => console.log(`[halfhour ${Math.round((Date.now() - t0) / 1000)}s] ${text}`), t0 = Date.now();
  const stored = () => s.page.evaluate(async () => {
    const database = await new Promise((done, failed) => { const r = indexedDB.open("semio-local-documents"); r.onsuccess = () => done(r.result); r.onerror = () => failed(r.error); });
    const read = (set, what) => new Promise(done => { const r = database.transaction(set).objectStore(set)[what](); r.onsuccess = () => done(r.result); });
    const heads = await read("heads", "getAll"), rows = [...database.objectStoreNames];
    database.close();
    return { head: Math.max(0, ...heads.map(h => h.bytes ?? 0)), revision: Math.max(0, ...heads.map(h => Number(h.revision) || 0)), stores: rows.join(","), usage: (await navigator.storage.estimate()).usage };
  });
  const layers = async () => { const d = await s.doc(); await s.shut(); return all(d); };
  let seed = 11; const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
  const stroke = async () => {
    const x0 = 0.22 + random() * 0.45, y0 = 0.15 + random() * 0.55, w = 0.08 + random() * 0.14, h = 0.03 + random() * 0.1, k = 2 + random() * 4, points = 240 + Math.floor(random() * 200);
    const box = await s.canvas.boundingBox(), at = i => { const t = i / points; return { x: box.x + box.width * (x0 + w * t + 0.01 * Math.sin(t * k * 9)), y: box.y + box.height * (y0 + h * Math.sin(t * k * Math.PI) + 0.008 * Math.cos(t * 31)) }; };
    const send = (type, point, buttons) => cdp.send("Input.dispatchMouseEvent", { type, ...point, button: "left", buttons, clickCount: 1 });
    await send("mouseMoved", at(0), 0); await send("mousePressed", at(0), 1);
    for (let i = 1; i <= points; i += 12) await Promise.all(Array.from({ length: Math.min(12, points - i + 1) }, (_, j) => send("mouseMoved", at(i + j), 1)));
    await send("mouseReleased", at(points), 0);
  };
  let made = 0, texts = 0;
  const cdp = await s.page.context().newCDPSession(s.page);
  for (const target of [60, 120, 250]) {
    const began = Date.now();
    while (made < target) {
      await s.surface.focus(); await s.page.keyboard.press(made % 2 ? "k" : "b"); await sleep(150);
      await stroke(); made++; await sleep(250);
      if (made % 10 === 0) say(`${made} strokes made, ${s.warnings.filter(w => /stalled|unconfirmed|trapped|library\.failed|more than/.test(w)).length} held lines`);
      if (made % 25 === 0) {
        await s.surface.focus(); await s.page.keyboard.press("t"); await sleep(600); await s.page.mouse.click(...await s.at([0.24 + random() * 0.3, 0.72 + random() * 0.1])); await s.editorOpen().catch(() => say(`the text editor did not open within 30 s at text ${texts + 1}`)); await sleep(500); await s.page.keyboard.type(`Notiz ${++texts}: Grüße aus Zürich`, { delay: 40 }); await s.page.keyboard.press("Escape"); await sleep(600);
        const swatch = s.page.locator('[id*="fillColor.swatch."]').first(); if (await swatch.isVisible()) await swatch.click();
      }
      if (s.warnings.some(w => /stalled|unconfirmed|trapped|library\.failed|more than/.test(w)) || await s.page.getByText("Plugin Recovery").isVisible()) break;
    }
    await s.page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible", timeout: 120000 }).catch(() => say("never says saved"));
    await sleep(3000);
    let before;
    try { before = await layers(); } catch (error) { say(`no export at ${made} strokes: ${error.message.split("\n")[0].slice(0, 100)}`); }
    const size = await stored();
    say(`${made} strokes, ${texts} texts, drawn in ${Math.round((Date.now() - began) / 1000)} s: ${before?.length ?? "?"} layers, stored head ${size.head} bytes (${Math.round(size.head / 1024)} KB), origin usage ${Math.round(size.usage / 1024)} KB; stores ${size.stores}`);
    await s.page.screenshot({ path: `${s.folder}/${target}-before.png` });
    const reloading = Date.now();
    await s.page.reload({ waitUntil: "domcontentloaded" });
    try {
      await s.ready(); const shown = Date.now() - reloading; await sleep(8000);
      const after = await layers();
      const sentences = (await s.page.locator('[role="alert"],[role="status"]:not([data-semio-announcer]),[role="dialog"]').allInnerTexts()).join(" | ").replace(/\s+/g, " ").slice(0, 300);
      say(`reload: ready after ${shown} ms, ${after.length} layers (${before && JSON.stringify(after) === JSON.stringify(before) ? "identical" : "DIFFERENT"}); says ${sentences}`);
    } catch (error) { say(`reload FAILED after ${Date.now() - reloading} ms: ${error.message.split("\n")[0].slice(0, 150)} | ${(await s.page.locator("body").innerText()).replace(/\s+/g, " ").slice(0, 300)}`); await s.page.screenshot({ path: `${s.folder}/${target}-reload-failed.png` }); break; }
    await s.page.screenshot({ path: `${s.folder}/${target}-after.png` });
    const held = s.warnings.filter(w => /refused|stalled|unconfirmed|trapped|failed/.test(w) && !/setCamera|noteShellCommand refused: not-applied/.test(w)).slice(-3);
    if (held.length) say(`console: ${held.join(" || ").slice(0, 500)}`);
    await s.panel("artifact"); await s.panel("inspection");
  }
};
