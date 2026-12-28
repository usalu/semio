/** 🖌️ Half an hour of drawing: freehand strokes at a hand's pace, the tool chosen once unless REKEY=1 (it must stay chosen) up to each of TARGETS (100,250,500), alternating MOVES (400,800); every stroke counted, the plugin worker's WebAssembly memory, a reload after each target. Run with --bare and WALK_SW=block. */
export default async (s, { all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), t0 = Date.now();
  const say = text => console.log(`[long ${Math.round((Date.now() - t0) / 1000)}s] ${text}`);
  const hook = `;(() => { const held = self.__memories = new Set(); const keep = (instance, imports) => { for (const value of Object.values(instance?.exports ?? {})) if (value instanceof WebAssembly.Memory) held.add(value); for (const module of Object.values(imports ?? {})) for (const value of Object.values(module ?? {})) if (value instanceof WebAssembly.Memory) held.add(value); };
    const Instance = WebAssembly.Instance; WebAssembly.Instance = new Proxy(Instance, { construct(target, args) { const made = Reflect.construct(target, args); keep(made, args[1]); return made; } });
    for (const name of ["instantiate", "instantiateStreaming"]) { const original = WebAssembly[name].bind(WebAssembly); WebAssembly[name] = async (source, imports) => { const result = await original(source, imports); keep(result.instance ?? result, imports); return result; }; } })();\n`;
  let hooked = 0;
  await s.page.route(/shard-worker\.js|%F0%9F%9F%A8%EF%B8%8Fshard-worker|🟨️shard-worker/, async route => { const response = await route.fetch(); hooked++; await route.fulfill({ response, body: hook + await response.text() }); });
  await s.goto(); await s.blank(); await s.panel("artifact");
  const memory = async () => {
    const sizes = [];
    for (const worker of s.page.workers()) try { const list = await Promise.race([worker.evaluate(() => [...(self.__memories ?? [])].map(m => Math.round(m.buffer.byteLength / 1048576))), sleep(20000).then(() => ["busy"])]); if (list.length) sizes.push(list.join("+")); } catch {}
    return sizes.join(" | ") || "unreadable";
  };
  const cdp = await s.page.context().newCDPSession(s.page);
  let seed = 5; const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
  const stroke = async points => {
    const x0 = 0.2 + random() * 0.4, y0 = 0.15 + random() * 0.5, w = 0.15 + random() * 0.15, h = 0.06 + random() * 0.12;
    const box = await s.canvas.boundingBox(), at = i => { const t = i / points; return { x: box.x + box.width * (x0 + w * t + 0.015 * Math.sin(t * 40)), y: box.y + box.height * (y0 + h * Math.sin(t * 13) + 0.012 * Math.cos(t * 57)) }; };
    const send = (type, i, buttons) => cdp.send("Input.dispatchMouseEvent", { type, ...at(i), button: "left", buttons, clickCount: 1 });
    await send("mouseMoved", 0, 0); await send("mousePressed", 0, 1);
    const began = Date.now();
    for (let i = 1; i <= points; i++) { const sent = send("mouseMoved", i, 1); await sleep(Math.max(0, began + i * 16 - Date.now())); void sent.catch(() => undefined); }
    await send("mouseReleased", points, 0);
  };
  const stopped = async () => await s.page.getByText(/Plugin Recovery/).isVisible() || s.warnings.some(w => /trapped|memory|unconfirmed/i.test(w)) || s.consoleErrors.some(w => /trapped|out of memory|memory access/i.test(w));
  const paths = async () => { const d = await s.doc(); await s.shut(); return all(d).filter(l => l.kind === "path"); };
  say(`start: memory ${await memory()} MiB (worker script hooked ${hooked} times)`);
  const targets = (process.env.TARGETS ?? "100,250,500").split(",").map(Number), moves = (process.env.MOVES ?? "400,800").split(",").map(Number);
  const status = s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const count = async () => { if (!await status.isVisible()) await s.page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); return Number((await status.textContent()).match(/(\d+) (?:layers?|Ebenen?)/)?.[1] ?? 0); };
  const lost = [];
  let made = 0, halted = false, held = 0;
  for (const target of targets) {
    while (made < target && !halted) {
      if (made === 0 || process.env.REKEY === "1") { await s.surface.focus(); await s.page.keyboard.press("b"); await sleep(200); }
      const points = moves[made % moves.length]; await stroke(points); made++;
      await s.page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible", timeout: 60000 }).catch(() => undefined);
      await sleep(500);
      const now = await count();
      if (now <= held) lost.push(made); else held = now;
      if (made % 10 === 0) say(`stroke ${made}: ${held} layers, ${lost.length} lost, memory ${await memory()} MiB`);
      if (await stopped()) { halted = true; say(`STOPPED at stroke ${made} (${points} moves)`); }
    }
    await sleep(60000); say(`after a minute of rest at ${made} strokes: memory ${await memory()} MiB; lost strokes ${lost.join(",") || "none"}`);
    const reloading = Date.now();
    await s.page.reload({ waitUntil: "domcontentloaded" });
    try { await s.ready(); const shown = Date.now() - reloading; await sleep(8000); await s.panel("artifact"); held = await count(); say(`reload at ${made}: ready after ${shown} ms, ${held} of ${made} strokes are there`); }
    catch (error) { say(`reload at ${made} FAILED: ${error.message.split("\n")[0].slice(0, 120)} | ${(await s.page.locator("body").innerText()).replace(/\s+/g, " ").slice(0, 300)}`); halted = true; }
    if (halted) break;
  }
  say(`RESULT strokes made ${made}, there ${held}, lost ${lost.length} ${lost.length ? `(${lost.join(",")})` : ""}`);
  await s.page.screenshot({ path: `${s.folder}/end-of-strokes.png` });
  const seen = (await s.page.locator('[role="alert"],[role="status"]:not([data-semio-announcer]),[role="dialog"]').allInnerTexts().catch(() => [])).join(" | ").replace(/\s+/g, " ").slice(0, 300);
  say(`on screen: ${await s.page.getByText(/Plugin Recovery/).isVisible() ? "Plugin Recovery panel" : "no recovery panel"}; says ${seen}`);
  say(`console: ${[...s.consoleErrors, ...s.warnings].filter(w => /trapped|memory|unconfirmed|stalled|capacity/i.test(w)).slice(0, 3).join(" || ").slice(0, 600) || "quiet"}`);
  await s.page.screenshot({ path: `${s.folder}/after-reload.png` });
};
