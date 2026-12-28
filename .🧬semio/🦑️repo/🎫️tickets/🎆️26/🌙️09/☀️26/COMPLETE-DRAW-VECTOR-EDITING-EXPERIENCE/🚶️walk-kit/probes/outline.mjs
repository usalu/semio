/** 🪢️ One long slow wavy (WAY=wave) or tight spiral (WAY=spiral) pencil stroke of SECONDS at 60 samples a second, THICK sets width 24 on it: does the picture keep up (pixel differences), can an older shape be selected, undo, reload. */
export default async (s, { all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), t0 = Date.now(), seconds = Number(process.env.SECONDS_DRAWN ?? 20), way = process.env.WAY ?? "wave", thick = !!process.env.THICK;
  const say = text => console.log(`[${way} ${seconds}s ${thick ? "thick" : "thin"} ${Math.round((Date.now() - t0) / 1000)}s] ${text}`);
  const fold = async () => { await s.shut(); for (const panel of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${panel}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${panel}"]`).first().click(); };
  const status = s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const state = async () => { if (!await status.isVisible()) await s.page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); return (await status.textContent()).replace(/\s+/g, " "); };
  const count = async () => Number((await state()).match(/(\d+) layers?/)?.[1] ?? -1), chosen = async () => Number((await state()).match(/(\d+) selected/)?.[1] ?? -1);
  await s.page.setViewportSize({ width: 1600, height: 1000 }); await fold(); await state();
  const picture = async name => { await s.page.mouse.move(5, 5); await sleep(600); const box = await s.canvas.boundingBox(); return (await s.page.screenshot({ clip: box, path: name && `${s.folder}/${name}.png` })).toString("base64"); };
  const differs = (a, b, r) => s.page.evaluate(async ([a, b, r]) => {
    const load = async data => { const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob()), c = new OffscreenCanvas(image.width, image.height).getContext("2d"); c.drawImage(image, 0, 0); return c.getImageData(Math.round(r[0] * image.width), Math.round(r[1] * image.height), Math.round((r[2] - r[0]) * image.width), Math.round((r[3] - r[1]) * image.height)).data; };
    const p = await load(a), q = await load(b); let n = 0; for (let i = 0; i < p.length; i += 4) if (Math.abs(p[i] - q[i]) + Math.abs(p[i + 1] - q[i + 1]) + Math.abs(p[i + 2] - q[i + 2]) > 30) n++; return n;
  }, [a, b, r]);
  const rectangle = async (x, y) => { await s.surface.focus(); await s.page.keyboard.press("r"); await sleep(500); const p = await s.at([x, y]), q = await s.at([x + 0.07, y + 0.08]); await s.clear(p, q); await s.page.mouse.move(...p); await s.page.mouse.down(); for (let j = 1; j <= 10; j++) { await s.page.mouse.move(p[0] + (q[0] - p[0]) * j / 10, p[1] + (q[1] - p[1]) * j / 10); await sleep(16); } await s.page.mouse.up(); await sleep(3000); };
  await sleep(3000);
  const older = [[0.24, 0.08], [0.38, 0.08]], region = ([x, y]) => [x - 0.01, y - 0.01, x + 0.08, y + 0.09], strokeRegion = [0.1, 0.25, 0.78, 0.92];
  for (const spot of older) await rectangle(...spot);
  await s.surface.focus(); await s.page.keyboard.press("Escape"); await sleep(1000);
  say(`two older rectangles: ${await count()} layers`);
  const cdp = await s.page.context().newCDPSession(s.page), box = await s.canvas.boundingBox(), points = seconds * 60;
  const spot = i => { const t = i / 60; if (way === "spiral") { const turn = 2 * Math.PI * t / 0.8, radius = 10 + 250 * i / points; return [0.44 + radius * Math.cos(turn) / box.width, 0.58 + radius * Math.sin(turn) / box.height]; }
    const row = t / 10, k = Math.floor(row), f = row - k; return [0.14 + 0.6 * (k % 2 ? 1 - f : f), 0.32 + 0.095 * k + 0.035 * Math.sin(2 * Math.PI * t / Number(process.env.PERIOD ?? 0.5))]; };
  const at = i => { const [x, y] = spot(i); return { x: box.x + box.width * x, y: box.y + box.height * y }; };
  const send = (type, i, buttons) => cdp.send("Input.dispatchMouseEvent", { type, ...at(i), button: "left", buttons, clickCount: 1 });
  await s.surface.focus(); await s.page.keyboard.press("b"); await sleep(1000);
  const before = await picture("1-before");
  await send("mouseMoved", 0, 0); await send("mousePressed", 0, 1); const began = Date.now();
  for (let i = 1; i <= points; i++) { const sent = send("mouseMoved", i, 1); await sleep(Math.max(0, began + i * 1000 / 60 - Date.now())); void sent.catch(() => undefined); }
  await send("mouseReleased", points, 0); const released = Date.now();
  say(`drawn ${points} samples in ${Math.round((released - began) / 1000)} s`);
  await s.page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible", timeout: 60000 }).catch(() => say("no saved mark within 60 s"));
  await sleep(6000);
  const drawn = await picture("2-stroke"); say(`STROKE: ${await count()} layers; changed pixels in the stroke area ${await differs(before, drawn, strokeRegion)}`);
  await rectangle(0.82, 0.78);
  const after = await picture("3-rectangle"); say(`RECTANGLE after it: ${await count()} layers; changed pixels at its place ${await differs(drawn, after, region([0.82, 0.78]))}`);
  await s.surface.focus(); await s.page.keyboard.press("v"); await sleep(800); await s.page.mouse.click(...await s.at([0.415, 0.12])); await sleep(2500);
  const picked = await picture("4-selected"); say(`SELECT older rectangle: ${await chosen()} selected; changed pixels around it ${await differs(after, picked, region(older[1]))}`);
  const notice = () => s.page.evaluate(() => { let n = [...document.querySelectorAll("button,a,[role=button]")].find(e => /^(Save as document|Als Dokument speichern)$/.test(e.textContent.trim())); if (!n) return "none"; while (n.parentElement && n.innerText.length < 90) n = n.parentElement; return n.innerText.replace(/\s+/g, " ").slice(0, 500); });
  const saved = async () => { try { const d = await s.doc(); await fold(); const found = all(d).filter(l => l.kind === "path"); return `${all(d).length} layers in export, path segments ${found.map(p => p.segments.length).join(",") || "none"}, widths ${found.map(p => p.attributes?.stroke?.width).join(",")}; notice: ${await notice()}`; } catch (error) { await fold().catch(() => undefined); return `export failed: ${error.message.split("\n")[0].slice(0, 90)}`; } };
  say(`SAVED: ${await saved()}`);
  if (thick) {
    await s.surface.focus(); await s.page.keyboard.press("Escape"); await sleep(800); await s.page.mouse.click(...await s.at(spot(0))); await sleep(2500); say(`stroke clicked: ${await chosen()} selected`);
    const thinShot = await picture("5-picked");
    try { if (!(await s.doc()).layers.find(l => l.kind === "path")?.attributes.stroke) await s.press("strokeEnabled.input"); await s.field("strokeWidth.input", 24, "stroke_width"); const from = Date.now(); let ms = 0; while (!ms && Date.now() - from < 30000) if (await differs(thinShot, await picture(), strokeRegion) > 30000) ms = Date.now() - from; say(`PAINTED: ${ms ? `${ms} ms after the commit` : "not within 30 s"}`); } catch (error) { say(`width: ${error.message.split("\n")[0].slice(0, 100)}`); }
    await sleep(6000); await fold(); const wide = await picture("6-thick");
    say(`WIDTH 24: changed pixels in the stroke area ${await differs(thinShot, wide, strokeRegion)}`);
    await rectangle(0.82, 0.62); const next = await picture("7-rectangle2"); say(`RECTANGLE after width: ${await count()} layers; changed pixels at its place ${await differs(wide, next, region([0.82, 0.62]))}; ${await saved()}`);
  }
  if (thick) {
    await s.surface.focus(); await s.page.keyboard.press("v"); await sleep(800); await s.page.mouse.click(...await s.at([0.415, 0.12])); await sleep(2500); say(`SELECT after width: ${await chosen()} selected`);
  }
  let last = await picture("8-before-undo");
  for (let u = 1; u <= (process.env.NOUNDO ? 0 : thick ? 3 : 2); u++) { await s.surface.focus(); await s.page.keyboard.press("ControlOrMeta+z"); await sleep(4000); const now = await picture(`9-undo${u}`); say(`UNDO ${u}: ${await count()} layers; changed pixels stroke area ${await differs(last, now, strokeRegion)}, last rectangle ${await differs(last, now, region([0.82, 0.78]))}`); last = now; }
  await s.surface.focus(); await s.page.keyboard.press("Escape"); await sleep(1000); const final = await picture("11-before-reload"), held = await count();
  await s.page.reload({ waitUntil: "domcontentloaded" });
  try { await s.ready(); await sleep(12000); await fold(); await state(); const loaded = await picture("12-reloaded"); say(`RELOAD: ${held} layers before, ${await count()} after; changed pixels whole canvas ${await differs(final, loaded, [0, 0, 1, 1])}, stroke area against the empty one ${await differs(before, loaded, strokeRegion)}; ${await saved()}`); }
  catch (error) { say(`RELOAD failed: ${error.message.split("\n")[0].slice(0, 150)}`); await s.page.screenshot({ path: `${s.folder}/reload-failed.png` }); }
  say(`memory lines: ${s.warnings.filter(w => /linear memory/.test(w)).map(w => w.slice(0, 200)).join(' || ') || 'none'}`);
  say(`console: ${[...new Set([...s.consoleErrors, ...s.warnings].filter(w => !/setCamera/.test(w)).map(w => w.replace(/^\d+s /, "").slice(0, 220)))].slice(0, 6).join(" || ") || "quiet"}`);
};
