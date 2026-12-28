/** 🚶️ Twenty minutes of use at a person's pace, without waiting for states: draw, change, export, switch, reload, undo; says what was lost and how long changes take. */
export default async (s, { mod, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), started = Date.now(), minutes = Number(process.env.MINUTES ?? 20);
  const { appendFileSync } = await import("node:fs");
  const note = text => { const line = `[free] ${((Date.now() - started) / 60000).toFixed(1)}m ${text}`; console.log(line); appendFileSync(`${s.folder}/free.log`, line + "\n"); };
  const pause = () => sleep(300 + Math.random() * 600);
  let seed = 7; const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
  await s.page.setViewportSize({ width: 1600, height: 1000 });
  const spot = () => { const x = 0.24 + random() * 0.14, y = 0.2 + random() * 0.22; return [[x, y], [x + 0.06 + random() * 0.06, y + 0.06 + random() * 0.08]]; };
  const shut = async () => s.shut();
  const gesture = async (from, to) => { const p = await s.at(from), q = await s.at(to); await s.page.mouse.move(...p); await s.page.mouse.down(); await s.page.mouse.move(...q, { steps: 8 }); await s.page.mouse.up(); };
  const reaction = async act => { const before = await s.canvas.screenshot(), t = Date.now(); await act(); while (Date.now() - t < 15000) { if (!(await s.canvas.screenshot()).equals(before)) return Date.now() - t; await sleep(50); } return -1; };
  const read = async () => { const d = await s.doc(); return d; };
  const count = d => all(d).length;
  const times = [], saves = [];
  let held = 0;
  const trouble = () => { const lines = s.warnings.slice(held).filter(w => /refused|stalled|unconfirmed|trapped|not-calm|library\.failed/.test(w) && !/setCamera|noteShellCommand refused: not-applied/.test(w)); held = s.warnings.length; return lines; };
  const toasts = async () => (await s.page.locator('[role="alert"],[role="status"]:not([data-semio-announcer]),[role="dialog"]').allInnerTexts().catch(() => [])).map(t => t.replace(/\s+/g, " ").trim()).filter(t => t && !/^(Saved in this browser|Saving…|only on this device|Nothing selected|.* selected)$/.test(t));
  let expected = 0, round = 0, document = await read(); expected = count(document);
  const check = async step => { const d = await read(); await shut(); if (count(d) !== expected) { note(`round ${round} after ${step}: document ${count(d)} layers, expected ${expected} [${all(d).map(l => l.shapeKind ?? l.kind).join(",")}]`); await s.page.screenshot({ path: `${s.folder}/lost-${round}.png` }); expected = count(d); } };
  while (Date.now() - started < minutes * 60000) {
    round++;
    const tool = ["r", "o", "r", "l"][round % 4], [p, q] = spot();
    await s.surface.focus(); await s.page.keyboard.press(tool); await pause();
    const ms = await reaction(() => gesture(p, q)); times.push(ms); expected++; await pause();
    await check(`drawing with ${tool}`);
    await s.surface.focus(); await s.page.keyboard.press("v"); await pause();
    await s.page.mouse.click(...await s.at([(p[0] + q[0]) / 2, (p[1] + q[1]) / 2])); await pause();
    times.push(await reaction(() => gesture([(p[0] + q[0]) / 2, (p[1] + q[1]) / 2], [(p[0] + q[0]) / 2 + 0.04, (p[1] + q[1]) / 2 + 0.03]))); await pause();
    await s.page.keyboard.press("ArrowRight"); await pause(); await s.page.keyboard.press("ArrowDown"); await pause();
    await check("move and arrows");
    if (round % 3 === 0) { await s.page.keyboard.press(`${mod}+d`); expected++; await pause(); await s.page.keyboard.press("Delete"); expected--; await pause(); await check("duplicate and delete"); }
    if (round % 4 === 0) { await s.page.keyboard.press(`${mod}+z`); await pause(); await s.page.keyboard.press(`${mod}+Shift+z`); await sleep(2000); await check("undo and redo"); }
    if (round % 5 === 0) { await s.page.keyboard.press("t"); await pause(); await s.page.mouse.click(...await s.at([0.25 + random() * 0.1, 0.55 + random() * 0.05])); await sleep(1800); await s.page.keyboard.type(`Zeile ${round}`, { delay: 90 }); await s.page.keyboard.press("Escape"); expected++; await pause(); await check("text"); }
    if (round % 3 === 1) { const t = Date.now(); await s.page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible", timeout: 20000 }).catch(() => undefined); saves.push(Date.now() - t); }
    if (round % 8 === 0) {
      const before = await read(); await shut(); await sleep(1500);
      await s.page.reload({ waitUntil: "domcontentloaded" }); await s.ready(); await sleep(2000 + random() * 3000);
      const after = await read(); await shut();
      note(`reload: ${count(before)} layers before, ${count(after)} after, ${JSON.stringify(before.layers) === JSON.stringify(after.layers) ? "identical" : "DIFFERENT"}`);
      expected = count(after);
    }
    if (round % 11 === 0) {
      const here = await read(); await shut();
      const fileMenu = async () => { for (const name of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${name}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${name}"]`).first().click(); await s.page.getByText("File", { exact: true }).first().click(); };
      await s.page.setViewportSize({ width: 2400, height: 1000 });
      await fileMenu(); await s.page.getByRole("menuitem", { name: /^New document$/ }).first().click(); await sleep(2500);
      await s.page.keyboard.press("r"); await gesture([0.3, 0.3], [0.45, 0.5]); await sleep(1500);
      await fileMenu(); await s.page.getByRole("menuitem", { name: /Documents in this browser/ }).first().click(); await sleep(1500);
      const rows = s.page.locator('[data-semio-document-id] [data-semio-action="open"]');
      if (await rows.count() > 1) { await rows.nth(1).click(); await sleep(3000); await s.ready(); }
      const back = await read(); await shut(); await s.page.setViewportSize({ width: 1600, height: 1000 });
      note(`switch away and back: ${count(here)} layers before, ${count(back)} after, ${JSON.stringify(here.layers) === JSON.stringify(back.layers) ? "identical" : "DIFFERENT"}`);
      expected = count(back);
    }
    const lines = trouble(), said = await toasts();
    if (lines.length) note(`round ${round} console: ${lines.slice(0, 2).join(" || ").slice(0, 400)}`);
    if (said.length) note(`round ${round} says: ${said.join(" | ").slice(0, 250)}`);
    if (ms < 0) { note(`round ${round}: a drawn shape never appeared`); await s.page.screenshot({ path: `${s.folder}/noshape-${round}.png` }); }
    if (await s.page.getByText("Plugin Recovery").isVisible()) { note(`round ${round}: PLUGIN STOPPED`); await s.page.screenshot({ path: `${s.folder}/stopped.png` }); break; }
    if (round % 5 === 0) note(`round ${round}: ${expected} layers, reaction median ${times.filter(t => t >= 0).sort((x, y) => x - y)[times.length >> 1]} ms, worst ${Math.max(...times)} ms, saved after median ${saves.sort((x, y) => x - y)[saves.length >> 1]} ms`);
  }
  await s.page.screenshot({ path: `${s.folder}/final.png` });
  note(`done: ${round} rounds, ${expected} layers, never appeared ${times.filter(t => t < 0).length} of ${times.length}`);
};
