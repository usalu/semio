/** 🧊️ N pencil strokes (STROKES, default 40), then shapes one by one: the first gesture after which the program holds its lane. */
export default async (s, { all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), t0 = Date.now(), say = text => console.log(`[freeze ${Math.round((Date.now() - t0) / 1000)}s] ${text}`);
  for (const panel of ["artifact", "inspection"]) await s.page.locator(`button[id="framework.panel.${panel}"]`).first().click();
  const status = s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const count = async () => { if (!await status.isVisible()) await s.page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); return Number((await status.textContent()).match(/(\d+) (?:layers?|Ebenen?)/)?.[1] ?? 0); };
  const held = () => s.warnings.find(w => /command stalled|completion-unconfirmed/.test(w));
  const gesture = async (from, to, steps, pace) => { const p = await s.at(from), q = await s.at(to); await s.page.mouse.move(...p); await s.page.mouse.down(); for (let j = 1; j <= steps; j++) { const t = j / steps; await s.page.mouse.move(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t + 8 * Math.sin(t * 9)); await sleep(pace); } await s.page.mouse.up(); };
  const times = [];
  const landed = async before => { const released = performance.now(); while (performance.now() - released < 15000) { if (await count() > before) return Math.round(performance.now() - released); await sleep(20); } return -1; };
  const strokes = Number(process.env.STROKES ?? 40);
  await s.surface.focus(); await s.page.keyboard.press("b"); await sleep(600);
  for (let i = 0; i < strokes && !held(); i++) { const x = 0.2 + (i % 8) * 0.07, y = 0.12 + Math.floor(i / 8) * 0.07; const before = await count(); await gesture([x, y], [x + 0.05, y + 0.02], 60 + (i % 5) * 20, Number(process.env.PACE ?? 8)); times.push(await landed(before)); await sleep(500); }
  say(`release to counted, ms per stroke: ${times.join(",")}`);
  await sleep(Number(process.env.SETTLE ?? 0));
  say(`${strokes} strokes made: ${await count()} layers; held: ${held()?.slice(0, 250) ?? "nothing"}`);
  for (let i = 0; i < 6; i++) {
    const x = 0.22 + (i % 3) * 0.12, y = 0.55 + Math.floor(i / 3) * 0.14;
    await sleep(i === 0 ? Number(process.env.PAUSE ?? 0) : 0); await s.surface.focus(); await s.page.keyboard.press(["r", "o"][i % 2]); await sleep(600);
    const before = await count(); await gesture([x, y], [x + 0.06, y + 0.09], 12, 16); const took = await landed(before); say(`shape ${i + 1} counted after ${took} ms`); await sleep(8000);
    say(`shape ${i + 1}: ${await count()} layers; held: ${held()?.slice(0, 250) ?? "nothing"}`);
    await s.page.screenshot({ path: `${s.folder}/shape-${i + 1}.png` });
    if (held()) break;
  }
  await sleep(10000);
  try { const d = await s.doc(); say(`export ok, ${all(d).length} layers`); } catch (error) { say(`no export: ${error.message.split("\n")[0].slice(0, 100)}`); }
};
