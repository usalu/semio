/** 🏹️ Arrow keys on a selected rectangle, on two rectangles and on a text: inspector position after every press, undo presses back to the start, export before and after. */
export default async (s, { all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), say = text => console.log(`[arrows] ${text}`);
  await s.page.setViewportSize({ width: 1600, height: 1000 }); await s.panel("inspection"); await sleep(3000);
  const draw = async (x, y) => { await s.surface.focus(); await s.page.keyboard.press("r"); await sleep(600); await s.drag([x, y], [x + 0.08, y + 0.1]); await sleep(3000); };
  const value = async id => { const input = s.page.locator(`[id$="drawing-inspector.${id}"]`).first(); return await input.isVisible() ? await input.inputValue().catch(() => input.textContent()) : "-"; };
  const where = async () => `${await value("setX.input")}/${await value("setY.input")}`;
  const places = async () => { const d = await s.doc(); await s.shut(); return all(d).map(l => `${l.kind}:${JSON.stringify(l.transform ?? l.position ?? l.geometry ?? l.shape ?? {}).slice(0, 160)}`).join(" ; "); };
  const press = async (label, act) => { await s.surface.focus(); const was = await where(); await act(); await sleep(2500); say(`${label}: inspector X/Y ${was} -> ${await where()}`); };
  const held = async key => { await s.page.keyboard.down(key); await sleep(500); for (let i = 0; i < 45; i++) { await s.page.keyboard.down(key); await sleep(33); } await s.page.keyboard.up(key); };
  const round = async name => {
    const start = await where(); say(`${name}: start X/Y ${start}; export ${await places()}`);
    for (const key of ["ArrowRight", "ArrowDown", "ArrowLeft", "ArrowUp"]) await press(`${name} tap ${key}`, () => s.page.keyboard.press(key));
    for (const key of ["ArrowRight", "ArrowDown", "ArrowLeft", "ArrowUp"]) await press(`${name} Shift+${key}`, () => s.page.keyboard.press(`Shift+${key}`));
    await press(`${name} ArrowRight held 2 s (46 keydowns)`, () => held("ArrowRight"));
    await sleep(4000); const end = await where(); say(`${name}: after all presses X/Y ${end}; export ${await places()}`);
    let undos = 0; while (await where() !== start && undos < 15) { await s.surface.focus(); await s.page.keyboard.press("ControlOrMeta+z"); undos++; await sleep(2000); say(`${name}: undo ${undos} -> X/Y ${await where()}`); }
    say(`${name}: ${undos} undo presses to get from ${end} to ${await where()} (start ${start}); export ${await places()}`);
  };
  const select = async (x, y) => { await s.surface.focus(); await s.page.keyboard.press("v"); await sleep(800); await s.click([x, y]); await sleep(2500); };
  await draw(0.3, 0.3); await select(0.34, 0.35); await round("one rectangle");
  await draw(0.5, 0.3); await s.surface.focus(); await s.page.keyboard.press("v"); await sleep(600); await s.page.keyboard.press("ControlOrMeta+a"); await sleep(2500); await s.page.screenshot({ path: `${s.folder}/two.png` }); await round("two rectangles");
  await s.surface.focus(); await s.page.keyboard.press("t"); await sleep(600); await s.click([0.4, 0.65]); await sleep(4000); await s.page.keyboard.type("Haus", { delay: 80 }); await s.page.keyboard.press("Escape"); await sleep(3000);
  await s.surface.focus(); await s.page.keyboard.press("v"); await sleep(800); await s.page.keyboard.press("Escape"); await sleep(800); await s.click([0.41, 0.65]); await sleep(2500); await s.page.screenshot({ path: `${s.folder}/text.png` }); await round("text");
  say(`console: ${[...new Set([...s.consoleErrors, ...s.warnings].filter(w => !/setCamera|linear memory/.test(w)).map(w => w.replace(/^\d+s /, "").slice(0, 200)))].slice(0, 5).join(" || ") || "quiet"}`);
};
