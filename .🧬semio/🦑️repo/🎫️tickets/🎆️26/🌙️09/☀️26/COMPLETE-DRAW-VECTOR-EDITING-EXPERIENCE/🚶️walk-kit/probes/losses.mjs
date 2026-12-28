/** 🔬️ Three suspects of the free round, each said for itself: WAY=text|undo|switch. */
export default async (s, { mod, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), way = process.env.WAY;
  const say = (...x) => console.log(`[${way}]`, ...x);
  const gesture = async (from, to) => { const p = await s.at(from), q = await s.at(to); await s.page.mouse.move(...p); await s.page.mouse.down(); await s.page.mouse.move(...q, { steps: 8 }); await s.page.mouse.up(); };
  const content = async () => { const d = await s.doc(); await s.shut(); return all(d).map(l => l.kind === "text" ? `text:${l.content}` : l.shapeKind ?? l.kind).join(","); };
  const warnings = () => s.warnings.filter(w => /refused|stalled|unconfirmed/.test(w) && !/setCamera|noteShellCommand refused: not-applied/.test(w)).slice(-3).join(" || ").slice(0, 400);
  if (way === "text") {
    for (const wait of [300, 700, 1500, 3000]) {
      await s.surface.focus(); await s.page.keyboard.press("t"); await sleep(1500);
      await s.page.mouse.click(...await s.at([0.25, 0.2 + wait / 12000])); await sleep(wait); await s.page.keyboard.type(`Zeile ${wait}`, { delay: 90 }); await s.page.keyboard.press("Escape"); await sleep(2000);
      say(`typing ${wait} ms after the click:`, (await content()).split(",").at(-1));
    }
  } else if (way === "undo") {
    for (let round = 1; round <= 4; round++) {
      await s.surface.focus(); await s.page.keyboard.press("r"); await sleep(600); await gesture([0.25, 0.15 + round * 0.1], [0.32, 0.22 + round * 0.1]); await sleep(600);
      await s.surface.focus(); await s.page.keyboard.press("v"); await sleep(600); await s.page.mouse.click(...await s.at([0.285, 0.185 + round * 0.1])); await sleep(600);
      await gesture([0.285, 0.185 + round * 0.1], [0.325, 0.215 + round * 0.1]); await sleep(600); await s.page.keyboard.press("ArrowRight"); await sleep(600); await s.page.keyboard.press("ArrowDown"); await sleep(600);
      const before = await content();
      await s.surface.focus(); await s.page.keyboard.press(`${mod}+z`); await sleep(600); await s.page.keyboard.press(`${mod}+Shift+z`); await sleep(2500);
      say(`round ${round}: before undo+redo ${before.split(",").length} layers, after ${(await content()).split(",").length}`, warnings());
    }
  } else {
    await s.page.setViewportSize({ width: 2400, height: 1000 });
    const fileMenu = async () => { for (const name of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${name}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${name}"]`).first().click(); await s.page.getByText("File", { exact: true }).first().click(); };
    await s.tool("shapeRect", "r"); await gesture([0.3, 0.3], [0.45, 0.5]); await sleep(1500);
    await fileMenu(); await s.page.getByRole("menuitem", { name: /^New document$/ }).first().click(); await sleep(8000);
    await s.tool("shapeEllipse", "o"); await gesture([0.55, 0.3], [0.7, 0.5]); await sleep(2000);
    for (let turn = 1; turn <= 3; turn++) {
      await fileMenu(); await s.page.getByRole("menuitem", { name: /Documents in this browser/ }).first().click(); await sleep(1500);
      const t = Date.now(); await s.page.locator('[data-semio-document-id] [data-semio-action="open"]').nth(1).click(); await sleep(3000); await s.ready();
      await s.page.screenshot({ path: `${s.folder}/switch-${turn}.png` });
      try { say(`switch ${turn}: export after ${Date.now() - t} ms gives`, await content()); }
      catch (error) { say(`switch ${turn}: NO export (${error.message.split("\n")[0].slice(0, 80)})`, warnings()); await s.page.screenshot({ path: `${s.folder}/noexport-${turn}.png` }); await sleep(20000); try { say("a second try gives", await content()); } catch { say("a second try fails too", warnings()); break; } }
    }
  }
};
