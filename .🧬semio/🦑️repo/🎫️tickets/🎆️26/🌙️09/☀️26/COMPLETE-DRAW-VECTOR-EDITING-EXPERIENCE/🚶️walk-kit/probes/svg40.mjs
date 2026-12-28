/** 📥️ A 40 KB SVG of 440 rectangles imported into an empty drawing: seconds until it shows, or what the screen says after three minutes. */
export default async (s) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const rects = n => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">${Array.from({ length: n }, (_, i) => `<rect x="${(i % 25) * 40}" y="${Math.floor(i / 25) * 40}" width="30" height="30" fill="#1f77e0" stroke="#000000" stroke-width="1"/>`).join("")}</svg>`;
  const n = Number(process.env.N ?? 440), started = Date.now();
  for (let k = 0; k < Number(process.env.NEAR ?? 0); k++) {
    await s.surface.focus(); await s.page.keyboard.press("b"); await sleep(400);
    const box = await s.canvas.boundingBox(), at = i => [box.x + box.width * (0.33 + 0.07 * Math.sin(i / (23 + k)) + 0.03 * Math.sin(i / 3)), box.y + box.height * (0.3 + 0.09 * Math.cos(i / (17 + k)) + 0.02 * Math.cos(i / 2.3))];
    await s.page.mouse.move(...at(0)); await s.page.mouse.down(); for (let i = 1; i < 500; i += 2) await s.page.mouse.move(...at(i)); await s.page.mouse.up(); await sleep(2500);
  }
  if (process.env.NEAR) console.log(`[svg40] after ${process.env.NEAR} dense strokes, on screen: ${(await s.page.getByText(/limit of this preview/).first().innerText().catch(() => "no limit sentence")).slice(0, 120)}`);
  await s.importFile("importDocument", { name: "forty.svg", mimeType: "image/svg+xml", buffer: Buffer.from(rects(n)) });
  await sleep(3000);
  for (let i = 0; i < 36; i++) {
    const loading = await s.page.getByText(/still loading|noch geladen/).isVisible().catch(() => false);
    const bar = (await s.page.locator("body").innerText()).match(/Loading document: [\d,.]+ (?:of|von) [\d,.]+/)?.[0] ?? "";
    console.log(`[svg40] ${n} rects, +${Math.round((Date.now() - started) / 1000)} s: ${loading ? "loading" : "shown"} ${bar}`);
    if (!loading) break;
    await sleep(5000);
  }
  await s.page.screenshot({ path: `${s.folder}/svg40.png` });
};
