/** 🎚️ Commits stroke width and opacity on a selected rectangle and checks that the canvas paints the committed value. */
export default async s => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), say = text => console.log(`[scrub] ${text}`);
  await s.page.setViewportSize({ width: 1600, height: 1000 }); await s.panel("inspection"); await sleep(3000);
  await s.surface.focus(); await s.page.keyboard.press("r"); await sleep(600); await s.drag([0.3, 0.3], [0.45, 0.5]); await sleep(3000);
  await s.surface.focus(); await s.page.keyboard.press("v"); await sleep(800); await s.click([0.36, 0.4]); await sleep(3000);
  const shot = async name => (await s.canvas.screenshot({ path: `${s.folder}/${name}.png` })).toString("base64");
  let before = await shot("0-start");
  for (const [id, value, key] of [["strokeWidth.input", 24, "stroke_width"], ["opacity.input", 0.3, "opacity"]]) {
    try { await s.field(id, value, key); await sleep(4000); const after = await shot(id); const input = await s.inspector(id); say(`${id} committed ${value}: field shows ${await input.inputValue()}, canvas ${after === before ? "SAME" : "changed"}`); before = after; }
    catch (error) { say(`${id}: ${error.message.split("\n")[0].slice(0, 120)}`); }
  }
  const layer = (await s.doc()).layers[0]; say(`export: opacity ${layer.opacity}, attributes ${JSON.stringify(layer.attributes).slice(0, 300)}`);
};
