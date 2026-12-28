/** 🔬️ Shift-click a second rectangle, with TOOL/KEY, with and without the deselect chord first. */
export default async (s, { a, mod }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const status = async () => { const b = s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]'); if (!await b.isVisible()) await s.page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); await sleep(1500); return (await b.innerText()).replace(/\s+/g, " "); };
  await s.shape(a); await s.shape([[0.55, 0.3], [0.7, 0.5]]);
  await s.tool(process.env.TOOL, process.env.KEY); await sleep(1000);
  console.log("[shift] start", await status());
  if (process.env.CHORD) { await s.key(`${mod}+Shift+a`); console.log("[shift] after chord", await status()); }
  await s.click([0.37, 0.4]); console.log("[shift] after click 1", await status());
  await s.click([0.62, 0.4], { modifiers: ["Shift"] }); console.log("[shift] after shift-click 2", await status());
  await s.click([0.62, 0.4], { modifiers: ["Shift"] }); console.log("[shift] after shift-click 2 again", await status());
  await s.page.screenshot({ path: `${s.folder}/shift.png` });
};
