const drawn = async (mode) => {
  const png = (await page.screenshot()).toString("base64");
  return page.evaluate(async ({ png, mode }) => {
    const image = await createImageBitmap(await (await fetch("data:image/png;base64," + png)).blob());
    const canvas = new OffscreenCanvas(image.width, image.height), context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const data = mode === "2d" ? context.getImageData(800, 140, 630, 620).data : context.getImageData(1100, 205, 200, 210).data;
    let n = 0;
    for (let i = 0; i < data.length; i += 4) {
      const [r, g, b] = [data[i], data[i + 1], data[i + 2]];
      if (mode === "2d" ? r + g + b < 40 : r > 90 && r < 200 && Math.abs(r - g) < 14 && Math.abs(g - b) < 14) n++;
    }
    return n;
  }, { png, mode });
};
const time = async (mode, how) => {
  const t = Date.now();
  if (how === "reload") await page.reload({ timeout: 60000 }); else await page.goto("https://procedural.semio-tech.com/#/generation" + mode, { timeout: 60000 });
  let first = null, shell = null;
  while (Date.now() - t < 100000) {
    if (!shell && await page.getByText("Flow", { exact: true }).count()) shell = (Date.now() - t) / 1000;
    if (shell && (await drawn(mode)) > 1500) { first = (Date.now() - t) / 1000; break; }
    await page.waitForTimeout(500);
  }
  await page.screenshot({ path: dir + mode + "-" + how + ".png" });
  return { shell, first };
};
