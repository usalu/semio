/** 🧰️ A freehand tool stays chosen, and a tool key holds for the press that follows at once: TOOLS=name:key,… (default pencil:b,brush:k) each drawn three times after one key, then key and press together. */
export default async s => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), say = text => console.log(`[tool-stays] ${text}`);
  await s.goto(); await s.blank();
  const status = s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const count = async () => { if (!await status.isVisible()) await s.page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); return Number((await status.textContent()).match(/\d+/)?.[0] ?? NaN); };
  const cdp = await s.page.context().newCDPSession(s.page);
  let row = 0;
  const stroke = async () => {
    const box = await s.canvas.boundingBox(), y = box.y + box.height * (0.12 + (row++ % 12) * 0.065);
    const send = (type, x, buttons) => cdp.send("Input.dispatchMouseEvent", { type, x: box.x + box.width * x, y: y + 6 * Math.sin(x * 60), button: "left", buttons, clickCount: 1 });
    await send("mouseMoved", 0.25, 0); await send("mousePressed", 0.25, 1);
    for (let i = 1; i <= 30; i++) { await send("mouseMoved", 0.25 + i * 0.012, 1); await sleep(16); }
    await send("mouseReleased", 0.61, 0);
  };
  const gained = async act => { const before = await count(); await act(); await sleep(4000); return await count() - before; };
  const results = [];
  for (const [name, key] of (process.env.TOOLS ?? "pencil:b,brush:k").split(",").map(entry => entry.split(":"))) {
    await s.surface.focus(); await s.page.keyboard.press(key); await sleep(1000);
    const kept = await gained(async () => { for (let i = 0; i < 3; i++) { await stroke(); await sleep([50, 800, 300][i]); } });
    await s.surface.focus(); await s.page.keyboard.press("v"); await sleep(1000);
    const atOnce = await gained(async () => { await s.page.keyboard.press(key); await stroke(); });
    results.push(`${name}: three strokes after one key made ${kept} of 3; key then press at once made ${atOnce} of 1`);
  }
  for (const line of results) say(line);
  say(`RESULT ${results.every(line => /made 3 of 3;.*made 1 of 1/.test(line)) ? "pass" : "FAIL"}`);
  await s.page.screenshot({ path: `${s.folder}/tool-stays.png` });
};
