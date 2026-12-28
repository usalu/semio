/** 🔬️ Twelve separate pencil strokes on free paper with no panel open: after each, five seconds, the layer count; at the end the export. */
export default async (s, { all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  for (const panel of ["artifact", "inspection"]) await s.page.locator(`button[id="framework.panel.${panel}"]`).first().click();
  const status = s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const count = async () => { if (!await status.isVisible()) await s.page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); return Number((await status.textContent()).match(/(\d+) (?:layers?|Ebenen?)/)?.[1] ?? 0); };
  await s.surface.focus(); await s.page.keyboard.press("b"); await sleep(1500);
  const got = [];
  for (let i = 0; i < 12; i++) {
    const x = 0.36 + (i % 4) * 0.09, y = 0.15 + Math.floor(i / 4) * 0.15;
    if (process.env.KEY) { await s.surface.focus(); await s.page.keyboard.press("b"); await sleep(Number(process.env.KEY)); }
    const from = await s.at([x, y]);
    const under = await s.page.evaluate(([px, py]) => { const e = document.elementFromPoint(px, py); return `${e?.tagName} ${e?.closest("[data-slot]")?.getAttribute("data-slot") ?? ""}`; }, from);
    await s.page.mouse.move(...from); await s.page.mouse.down();
    for (let j = 1; j <= 40; j++) { await s.page.mouse.move(...await s.at([x + 0.0015 * j, y + 0.03 * Math.sin(j / 40 * Math.PI * 2)])); await sleep(8); }
    await s.page.mouse.up(); await sleep(Number(process.env.GAP ?? 5000));
    if (process.env.GAP) continue;
    got.push(await count());
    console.log(`[pencil] stroke ${i + 1} on ${under}: ${got.at(-1)} layers | pressed tool ${await s.page.locator('[aria-pressed="true"]').allInnerTexts().then(t => t.join("/").slice(0, 60))}`);
    await s.page.screenshot({ path: `${s.folder}/after-${i + 1}.png` });
  }
  if (process.env.GAP) { await sleep(15000); got.push(await count()); await s.page.screenshot({ path: `${s.folder}/gap-end.png` }); const said = (await s.page.locator('[role="alert"],[role="status"]:not([data-semio-announcer])').allInnerTexts()).join(" | ").replace(/\s+/g, " ").slice(0, 200); console.log(`[pencil] gap ${process.env.GAP} ms: says ${said}`); }
  const d = await s.doc(); console.log(`[pencil] gap ${process.env.GAP ?? 5000} export: ${all(d).length} layers; counts ${got.join(",")}; warnings ${s.warnings.filter(w => /refused|stalled|unconfirmed/.test(w) && !/setCamera|noteShellCommand/.test(w)).slice(-3).join(" || ").slice(0, 300)}`);
};
