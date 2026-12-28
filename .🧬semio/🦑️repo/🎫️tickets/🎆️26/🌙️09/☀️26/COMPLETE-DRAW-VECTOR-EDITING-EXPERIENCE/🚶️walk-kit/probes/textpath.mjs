/** 🔤️ Text on a half circle, both sides and a start offset: the canvas against the exported SVG's own `<textPath>` in the browser. */
export default async (s, { mod, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const { writeFileSync } = await import("node:fs");
  const shot = name => s.page.screenshot({ path: `${s.folder}/${name}.png` });
  const rect = await s.shape([[0.3, 0.2], [0.5, 0.4]]);
  const r = (await s.doc()).layers.find(l => l.id === rect);
  const canvas = await s.canvas.boundingBox(), scale = 0.2 * canvas.width / r.rect.width;
  const origin = [0.3 * canvas.width - (r.transform.x + r.rect.x) * scale, 0.2 * canvas.height - (r.transform.y + r.rect.y) * scale];
  await s.pick(rect); await s.key("Delete");
  await s.tool("shapeArc"); await s.drag([0.25, 0.25], [0.55, 0.65]); await sleep(1500);
  const arc = (await s.doc()).layers.at(-1);
  console.log("[textpath] arc", JSON.stringify(arc.segments).slice(0, 300));
  await s.tool("text", "t"); await s.click([0.3, 0.75]); await s.typeText("Abcdefghij 0123456789"); await s.page.keyboard.press("Escape");
  const text = (await s.expect("a text", d => all(d).some(l => l.kind === "text"))).layers.find(l => l.kind === "text");
  await s.tool("selectDirect", "a");
  await s.pick(text.id, arc.id);
  await s.press("attachTextToPath"); await sleep(2000);
  await shot("attached");
  const compare = async name => {
    const document = await s.doc(), svg = (await s.download("SVG", `${name}.svg`)).toString("utf8");
    console.log(`[textpath] ${name} textPath`, (svg.match(/<textPath[^>]*>/) ?? ["NONE"])[0].slice(0, 240), JSON.stringify(document.layers.find(l => l.kind === "text").textPath ?? document.layers.find(l => l.kind === "text").path ?? null).slice(0, 200));
    await s.key("Escape"); await s.click([0.62, 0.75]); await sleep(2500);
    const box = await s.canvas.boundingBox(), ours = await s.page.screenshot({ clip: box });
    const [, vx, vy, vw, vh] = svg.match(/viewBox="([-\d.e]+) ([-\d.e]+) ([-\d.e]+) ([-\d.e]+)"/).map(Number);
    const other = await s.page.context().newPage();
    await other.setViewportSize({ width: Math.round(box.width), height: Math.round(box.height) });
    await other.setContent(`<html><body style="margin:0;background:#fff;overflow:hidden"><div style="position:absolute;left:${origin[0] + vx * scale}px;top:${origin[1] + vy * scale}px">${svg.replace(/<\?xml[^>]*>/, "").replace(/<svg([^>]*?)\swidth="[^"]*"/, "<svg$1").replace(/<svg([^>]*?)\sheight="[^"]*"/, "<svg$1").replace("<svg", `<svg width="${vw * scale}" height="${vh * scale}"`)}</div></body></html>`);
    await sleep(1500);
    const theirs = await other.screenshot(); await other.close();
    writeFileSync(`${s.folder}/${name}-canvas.png`, ours); writeFileSync(`${s.folder}/${name}-browser.png`, theirs);
    const load = s.runtime.canvas.loadImage, a = await load(ours), b = await load(theirs), c = s.runtime.canvas.createCanvas(a.width, a.height), g = c.getContext("2d");
    const dark = image => { g.clearRect(0, 0, c.width, c.height); g.drawImage(image, 0, 0); const d = g.getImageData(0, 0, c.width, c.height).data; return i => d[i] < 90 && d[i + 1] < 90 && d[i + 2] < 90; };
    const inA = dark(a), inB = dark(b), out = g.createImageData(c.width, c.height);
    for (let i = 0; i < out.data.length; i += 4) { const x = inA(i), y = inB(i); out.data.set(x && y ? [0, 0, 0, 255] : x ? [230, 0, 0, 255] : y ? [0, 0, 230, 255] : [255, 255, 255, 255], i); }
    g.putImageData(out, 0, 0); writeFileSync(`${s.folder}/${name}-diff.png`, c.toBuffer("image/png"));
    await s.tool("selectDirect", "a"); await s.pick(text.id);
  };
  await compare("left");
  await s.field("textPathStartOffset", 40); await sleep(2000); await shot("offset");
  await compare("left-offset40");
  await s.choose("textPathSide", s.term("text_path_side_right")); await sleep(2000); await shot("side");
  await compare("right-offset40");
};
