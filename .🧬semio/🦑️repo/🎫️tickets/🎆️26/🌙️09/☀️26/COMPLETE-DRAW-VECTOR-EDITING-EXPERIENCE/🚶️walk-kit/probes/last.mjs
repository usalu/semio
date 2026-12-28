/** 🏁️ WAY=texts: ten texts in a fresh drawing. WAY=real: strokes, shapes counted one by one, colours at a hand's pace, ten texts, reload. A stuck cover is pressed "Go on" and reported. */
export default async (s, { all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), t0 = Date.now(), way = process.env.WAY;
  const say = text => console.log(`[${way} ${Math.round((Date.now() - t0) / 1000)}s] ${text}`), shot = name => s.page.screenshot({ path: `${s.folder}/${name}.png` });
  const fold = async () => { for (const panel of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${panel}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${panel}"]`).first().click(); };
  const status = s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const state = async () => { if (!await status.isVisible()) await s.page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); return (await status.textContent()).replace(/\s+/g, " "); };
  const count = async () => Number((await state()).match(/(\d+) (?:layers?|Ebenen?)/)?.[1] ?? 0);
  let stucks = 0;
  const unstuck = async where => {
    if (!await s.page.getByText(/Draw got stuck|hängt fest|ist stecken/).first().isVisible().catch(() => false)) return;
    stucks++; await shot(`stuck-${stucks}`); const before = await s.page.getByText(/Draw got stuck|hängt fest|ist stecken/).first().innerText();
    await s.page.getByText(/^(Go on|Weiterarbeiten|Weiter)$/).first().click(); await sleep(12000);
    say(`STUCK during ${where}: "${before}"; pressed Go on; now ${await state()}; cover still there: ${await s.page.getByText(/Draw got stuck/).first().isVisible().catch(() => false)}`); await shot(`after-go-on-${stucks}`);
  };
  await s.page.setViewportSize({ width: 1600, height: 1000 }); await fold();
  const gesture = async (from, to, steps, wave = 0) => { const p = await s.at(from), q = await s.at(to); await s.page.mouse.move(...p); await s.page.mouse.down(); for (let j = 1; j <= steps; j++) { const t = j / steps; await s.page.mouse.move(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t + wave * Math.sin(t * 9)); await sleep(8); } await s.page.mouse.up(); };
  const texts = async (label, spot) => {
    let late = 0;
    for (let i = 1; i <= 10; i++) {
      await unstuck(`text ${i}`);
      await s.surface.focus(); await s.page.keyboard.press("t"); await sleep(400);
      await s.page.mouse.click(...await s.at(spot(i))); await sleep(1500);
      if (await s.page.evaluate(() => document.activeElement?.getAttribute("aria-label")) === "Drawing") late++;
      await s.page.keyboard.type(`${label} ${i} Haus`, { delay: 60 }); await s.page.keyboard.press("Escape"); await sleep(1200);
    }
    await sleep(8000);
    const d = await s.doc(); await s.shut();
    const got = all(d).filter(l => l.kind === "text").map(l => l.content), missing = [], cut = [];
    for (let i = 1; i <= 10; i++) { const full = `${label} ${i} Haus`; if (!got.includes(full)) (got.some(g => g.length > 3 && full.endsWith(g)) ? cut : missing).push(i); }
    say(`RESULT texts ${label}: ${10 - missing.length - cut.length} of 10 complete, missing ${missing.join(",") || "none"}, beginning cut ${cut.join(",") || "none"}, editor late after 1.5 s in ${late}`);
    await shot(`texts-${label}`);
    return d;
  };
  if (way === "texts") { await texts("Neu", i => [0.3 + Math.floor((i - 1) / 5) * 0.2, 0.15 + ((i - 1) % 5) * 0.12]); }
  else {
    await s.surface.focus(); await s.page.keyboard.press("b"); await sleep(500);
    for (let i = 0; i < Number(process.env.STROKES ?? 24); i++) { await unstuck(`stroke ${i + 1}`); const x = 0.2 + (i % 8) * 0.07, y = 0.1 + Math.floor(i / 8) * 0.08; await gesture([x, y], [x + 0.05, y + 0.02], 50, 7); await sleep(600); }
    await sleep(8000); let held = await count(); say(`${process.env.STROKES ?? 24} strokes: ${held} layers`);
    const spots = [], lost = [];
    for (let i = 0; i < 10; i++) {
      await unstuck(`shape ${i + 1}`);
      const x = 0.22 + (i % 5) * 0.11, y = 0.45 + Math.floor(i / 5) * 0.17;
      await s.surface.focus(); await s.page.keyboard.press(["r", "o"][i % 2]); await sleep(500); await gesture([x, y], [x + 0.07, y + 0.1], 12); spots.push([x + 0.035, y + 0.05]);
      let now = held; for (let t = 0; t < 40 && now <= held; t++) { await sleep(250); now = await count(); }
      if (now <= held) { lost.push(i + 1); if (s.warnings.some(w => /stalled|unconfirmed/.test(w))) break; } held = now; await sleep(500);
    }
    say(`10 shapes drawn one by one: ${10 - lost.length} arrived, missing ${lost.join(",") || "none"}; ${held} layers`);
    if (process.env.SHAPESONLY) { await sleep(8000); say(`RESULT shapes only: held ${s.warnings.some(w => /stalled|unconfirmed/.test(w)) ? "FROZE" : "no freeze"}, ${await count()} layers`); return; }
    const colours = ["#e0401f", "#1f77e0", "#2ca02c", "#9467bd", "#ff7f0e", "#8c564b", "#d62728", "#17becf", "#bcbd22", "#7f7f7f"], selected = [];
    await s.surface.focus(); await s.page.keyboard.press("v"); await sleep(800);
    for (let i = 0; i < 10; i++) {
      await unstuck(`colour ${i + 1}`);
      await s.page.mouse.click(...await s.at(spots[i])); await sleep(2000);
      selected.push((await state()).match(/(\d+) (?:selected|ausgewählt)/)?.[1]);
      await s.field("fillColor.input", colours[i]).catch(error => say(`colour ${i + 1}: ${error.message.slice(0, 80)}`)); await sleep(2500); await fold();
    }
    const d = await s.doc(); await s.shut();
    const shapes = all(d).filter(l => l.kind === "shape");
    const is = (l, hex) => l?.attributes?.fill?.color && [1, 3, 5].every((o, c) => Math.abs(l.attributes.fill.color[c] - parseInt(hex.slice(o, o + 2), 16) / 255) < 0.01);
    const wrong = colours.map((hex, i) => shapes.some(l => is(l, hex)) ? null : i + 1).filter(Boolean);
    say(`colours by hand pace: ${10 - wrong.length} of 10 in the document, missing ${wrong.join(",") || "none"}; selected count after each click ${selected.join("")}`);
    await shot("coloured");
    const gone = stucks; await s.surface.focus(); await s.page.keyboard.press("r"); await sleep(500); const was = await count(); await gesture([0.3, 0.82], [0.4, 0.9], 12); await sleep(5000); say(`one more rectangle after ${gone} stuck cover(s): ${await count() - was} new layer`);
    const before = await texts("Lang", i => [0.8 + Math.floor((i - 1) / 5) * 0.08, 0.12 + ((i - 1) % 5) * 0.13]);
    await sleep(3000); const layers = await count();
    await s.page.reload({ waitUntil: "domcontentloaded" });
    try { const began = Date.now(); await s.ready(); await sleep(10000); const after = await s.doc(); await s.shut(); say(`RESULT reload: ${layers} layers before, ${await count()} after, ${JSON.stringify(before.layers) === JSON.stringify(after.layers) ? "identical" : "DIFFERENT"}, ready ${Date.now() - began - 10000} ms`); }
    catch (error) { say(`RESULT reload FAILED: ${error.message.split("\n")[0].slice(0, 200)}`); await shot("reload-failed"); }
  }
  say(`stuck covers: ${stucks}; console: ${s.warnings.filter(w => /stalled|unconfirmed|trapped|AliasCapacity|render fault/.test(w)).slice(0, 2).join(" || ").slice(0, 500) || "quiet"}`);
};
