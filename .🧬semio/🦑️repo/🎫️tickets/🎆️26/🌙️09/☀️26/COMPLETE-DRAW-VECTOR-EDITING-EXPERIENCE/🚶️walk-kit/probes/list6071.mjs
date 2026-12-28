/** 🔬️ WAY=colour|reorder-name|reorder-grip|f2|keys: the cases the coordinator listed for the second page. */
export default async (s, { a, b, mod, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), way = process.env.WAY;
  const say = (...x) => console.log(`[${way}]`, ...x), shot = name => s.page.screenshot({ path: `${s.folder}/${way}-${name}.png` });
  const doc = async () => all(await s.doc()), order = async () => (await s.doc()).layers.map(l => l.id.slice(0, 12)).join(" ");
  const x = await s.shape(a);
  if (way === "colour") {
    const y = await s.shape(b); await s.pick(y); await s.inspects(y); await s.field("fillColor.input", "#c02080"); await sleep(3000); say("fills after typing into the second", JSON.stringify((await doc()).map(l => l.attributes.fill?.color?.slice(0, 3).map(c => Math.round(c * 255)))));
    await s.pick(x); await s.inspects(x); say("document colours present, typing into the first shape"); await s.field("fillColor.input", "#1f77e0"); await sleep(3000); await shot("typed");
    say("fills", JSON.stringify((await doc()).map(l => l.attributes.fill?.color?.slice(0, 3).map(c => Math.round(c * 255)))), "warnings", s.warnings.slice(-3).join(" | ").slice(0, 400));
  } else if (way === "reorder-name" || way === "reorder-grip") {
    const y = await s.shape(b), z = await s.shape([[0.3, 0.6], [0.45, 0.75]]);
    say("before", await order());
    const row = await s.row(x), from = await row.boundingBox(), to = await (await s.row(z)).boundingBox();
    const startX = way === "reorder-name" ? from.x + 60 : from.x + from.width - 10;
    await s.page.mouse.move(startX, from.y + from.height / 2); await sleep(500); await s.page.mouse.down(); await sleep(300);
    await s.page.mouse.move(startX, to.y + to.height * 0.85, { steps: 20 }); await sleep(800); await shot("during"); await s.page.mouse.up(); await sleep(4000); await shot("after");
    say("after", await order());
  } else if (way === "f2") {
    await (await s.row(x)).click(); await sleep(1500);
    const focus = () => s.page.evaluate(() => `${document.activeElement?.tagName} ${document.activeElement?.id} ${document.activeElement?.value ?? ""}`);
    await s.page.keyboard.press("F2"); await sleep(2000); say("after F2 focus", await focus()); await shot("f2");
    await s.page.keyboard.press(`${mod}+a`); await s.page.keyboard.type("Fenster", { delay: 150 }); await s.page.keyboard.press("Enter"); await sleep(3000); say("name", (await doc()).map(l => l.name).join(","));
  } else {
    const tool = () => s.page.locator('[aria-pressed="true"][id^="framework."], [aria-pressed="true"][id^="ui."]').allInnerTexts().then(t => t.join("/").replace(/\s+/g, " ").slice(0, 80));
    const focus = () => s.page.evaluate(() => `${document.activeElement?.tagName} ${document.activeElement?.getAttribute("role") ?? ""} ${document.activeElement?.getAttribute("aria-label") ?? ""}`.slice(0, 80));
    const state = async label => { say(label, "layers", (await doc()).length, "pressed", await tool(), "focus", await focus()); await shot(label.replace(/\W+/g, "-")); };
    const click = async () => { await (await s.row(x)).click(); await sleep(2000); };
    await click(); await s.page.keyboard.press("Delete"); await sleep(3000); await state("control Delete after a click");
    await s.page.keyboard.press(`${mod}+z`); await sleep(3000); await state("undo");
    await click(); await s.page.keyboard.press("v"); await sleep(2000); await state("v"); await s.page.keyboard.press("Delete"); await sleep(3000); await state("Delete after v");
    if (!(await doc()).length) { await s.page.keyboard.press(`${mod}+z`); await sleep(3000); }
    await click(); await s.page.keyboard.press("p"); await sleep(2000); await state("p"); await s.page.keyboard.press("Delete"); await sleep(3000); await state("Delete after p");
    await s.page.keyboard.press(`${mod}+z`); await sleep(3000); await state("undo after p");
  }
};
