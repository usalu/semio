/** 📐️ The 2D preview's drawing box and whether it fits the Width value, shared by the night's checks. */
export const shape = async (page) => {
  const png = (await page.screenshot()).toString("base64");
  return page.evaluate(async (png) => {
    const image = await createImageBitmap(await (await fetch("data:image/png;base64," + png)).blob());
    const canvas = new OffscreenCanvas(image.width, image.height), context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const data = context.getImageData(800, 180, 630, 580).data;
    let x0 = 630, x1 = -1, y0 = 620, y1 = -1;
    for (let i = 0; i < data.length; i += 4) {
      const [r, g, b] = [data[i], data[i + 1], data[i + 2]];
      if (r + g + b < 62 || (Math.abs(r - 128) < 10 && Math.abs(g - 128) < 10 && Math.abs(b - 128) < 10)) { const x = (i / 4) % 630, y = Math.floor(i / 4 / 630); x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }
    }
    return x1 < 0 ? null : { width: x1 - x0 + 1, height: y1 - y0 + 1 };
  }, png);
};
export const value = (page) => page.evaluate(() => Number(((document.body.innerText + [...document.querySelectorAll("[aria-label]")].map((e) => e.getAttribute("aria-label")).join("\n")).match(/Width, slider, value ([0-9.]+)/) ?? [])[1]));
export const pill = (page) => page.evaluate(() => (document.body.innerText.match(/Computing[^\n]*|[0-9]+ not computed/) ?? [null])[0]);
export const state = async (page) => {
  const [seen, width, computing] = [await shape(page), await value(page), await pill(page)];
  return { drawn: !!seen && seen.height > 4 && Math.abs((seen.width / seen.height) * 11 - 1 - width) <= Math.max(2.5, width * 0.12), width: seen?.width ?? null, value: width, pill: computing };
};
