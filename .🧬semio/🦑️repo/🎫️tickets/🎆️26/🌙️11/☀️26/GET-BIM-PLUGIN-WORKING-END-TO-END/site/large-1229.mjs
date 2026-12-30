/** 🏙️ The Family House x3, x10 and x30 side by side at 20 m, imported: time to walls, plan, 3D, one more wall, three typed values; guest memory; do a menu and the window tabs answer while the analysis runs?
 * usage: BASE=url bun large-1229.mjs [3,10,30]  (writes acc1229/large/<port>/result.json and pictures) */
import { launch, visit, out, save, copiesFile, TAG } from "./lib-1229.mjs";
import { guestMemoryBytes } from "../bim-editor-speed.ts";

const folder = out("large", TAG), browser = await launch(), results = [];
for (const copies of (process.argv[2] ?? "3,10,30").split(",").map(Number)) {
  const r = { copies, probes: [], timeline: [] }; results.push(r);
  const keep = () => save(folder, `result-x${copies}.json`, r);
  let run;
  try {
    const made = await copiesFile(browser, folder, copies, 20); r.walls = made.walls;
    run = await visit(browser, folder); const { page, driver } = run;
    let memory = 0; r.peakMB = 0;
    page.on("console", (line) => { const bytes = guestMemoryBytes(line.text()); if (bytes !== null) { memory = bytes; r.peakMB = Math.max(r.peakMB, Math.round(bytes / 1e6)); } });
    await page.evaluate(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1")); await page.reload(); await run.ready();
    await driver.properties();
    const read = () => page.evaluate(() => { const row = document.querySelector('[id*="/bim-properties.summary.wall"]:not([id*="wall-type"]):not([id*="wall_type"])'); const world = document.querySelector('[data-surface-id="window:bim-edit-world"]'); return { walls: Number(row?.innerText.split("\n").at(-1)?.replace(/\D/g, "") || -1), revision: world?.getAttribute("data-world-geometry-revision") ?? "", progress: [...document.querySelectorAll('progress, [role="progressbar"]')].filter((e) => e.getClientRects().length).length, said: [...new Set([...document.querySelectorAll('[role="alert"]')].map((e) => e.innerText.replace(/\n/g, " ").trim()).filter(Boolean))].join(" / ").slice(0, 200) }; });
    const before = await read();
    await page.evaluate(() => { window.__gap = 0; let last = performance.now(); const tick = (now) => { window.__gap = Math.max(window.__gap, now - last); last = now; requestAnimationFrame(tick); }; requestAnimationFrame(tick); });
    let zero = 0;
    await driver.chooseFile(made.file, async () => { await driver.command("importModel"); await page.waitForTimeout(800); zero = Date.now(); const execute = page.locator('[id$=".importModel.execute"], [id$=".importModel-execute"]').first(); if (await execute.isVisible().catch(() => false)) await execute.click(); });
    zero ||= Date.now();
    const since = () => (Date.now() - zero) / 1000;
    const limit = copies > 20 ? 900 : copies > 5 ? 600 : 300;
    let previous = "", quiet = Date.now(), shots = 0;
    while (since() < limit) {
      await page.waitForTimeout(1500);
      const state = await read(), text = JSON.stringify(state);
      if (text !== previous) { r.timeline.push({ at: since(), ...state, memoryMB: Math.round(memory / 1e6) }); previous = text; quiet = Date.now(); }
      if (state.walls === made.walls && r.wallsAt === undefined) { r.wallsAt = since(); await run.shot(`x${copies}-walls`); }
      if (r.wallsAt !== undefined && state.revision !== before.revision && r.world3dAt === undefined) r.world3dAt = since();
      if (shots < 4 && since() > (shots + 1) * 15) await run.shot(`x${copies}-during-${++shots}`);
      if (shots && r.probes.length < 6) {
        const asked = Date.now();
        const menu = await page.locator('[id="ui.menuBar.help"]').click({ timeout: 30000 }).then(() => page.getByRole("menuitem").first().waitFor({ timeout: 30000 })).then(() => Date.now() - asked, () => "no answer"); await page.keyboard.press("Escape");
        const second = Date.now();
        const tab = await driver.tab("world").click({ timeout: 30000 }).then(() => Date.now() - second, () => "no answer");
        r.probes.push({ at: since(), menu, tab, busy: state.progress });
      }
      keep();
      if (r.wallsAt !== undefined && !state.progress && Date.now() - quiet > 25000) break;
    }
    r.settledAt = since(); r.frameGapMs = Math.round(await page.evaluate(() => window.__gap));
    await driver.show("plan"); await run.shot(`x${copies}-plan`); await driver.show("world"); await run.shot(`x${copies}-3d`); keep();
    if (r.wallsAt === undefined) throw new Error("the walls never came");
    await driver.focus("plan"); await driver.makeRoom(); await page.waitForTimeout(3000); await driver.arm("w");
    const a = await driver.within("plan", 0.3, 0.8), b = await driver.within("plan", 0.6, 0.8);
    await page.mouse.click(...a); await page.waitForTimeout(300);
    let started = Date.now(); await page.mouse.click(...b); await page.keyboard.press("Escape"); await page.keyboard.press("Escape");
    while (Date.now() - started < 180000 && (await read()).walls !== made.walls + 1) await page.waitForTimeout(500);
    r.moreWall = { walls: (await read()).walls, storedSeconds: (Date.now() - started) / 1000 };
    await page.waitForTimeout(3000); await run.shot(`x${copies}-one-more`); keep();
    await page.mouse.click((a[0] + b[0]) / 2, a[1]); await driver.properties();
    const field = driver.node("bim-properties.base_offset.input");
    await field.waitFor({ state: "visible", timeout: 60000 });
    r.typed = [];
    for (const value of ["0.1", "0.2", "0.35"]) {
      started = Date.now(); await field.click(); await page.keyboard.press("ControlOrMeta+a"); await page.keyboard.type(value); await page.keyboard.press("Enter");
      await page.waitForTimeout(1500); r.typed.push({ value, shown: await field.inputValue().catch(() => "?"), seconds: (Date.now() - started) / 1000 });
    }
    await run.shot(`x${copies}-typed`);
    started = Date.now();
    const model = await run.model(`x${copies}-after.json`);
    const added = Object.entries(model.walls).filter(([id]) => !made.data.walls[id]).map(([, wall]) => wall);
    r.stored = { walls: Object.keys(model.walls).length, added: added.map((wall) => wall.base_offset), exportSeconds: (Date.now() - started) / 1000 };
    r.settledMB = Math.round(memory / 1e6);
  } catch (error) { r.stopped = error.message.split("\n")[0]; await run?.shot(`x${copies}-stopped`).catch(() => {}); }
  if (run) { r.errors = [...run.errors, ...run.console].slice(0, 20); await run.close(); }
  keep(); console.log(JSON.stringify({ ...r, timeline: r.timeline.length, errors: r.errors?.slice(0, 4) }));
}
await browser.close();
