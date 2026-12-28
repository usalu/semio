/** 🔬️ One WAY per session: drag reorder, snap to objects, group then ungroup, F2 rename, the inspector's toggle ids. */
export default async (s, { a, b, mod, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms)), way = process.env.WAY;
  const say = (...x) => console.log(`[${way}]`, ...x), shot = name => s.page.screenshot({ path: `${s.folder}/${way}-${name}.png` });
  const names = async () => (await s.doc()).layers.map(l => `${l.kind}:${l.id.slice(0, 12)}${l.children ? `[${l.children.length}]` : ""}`).join(" ");
  const status = async () => { const e = s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]'); if (!await e.isVisible()) await s.page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); await sleep(800); return (await e.innerText()).replace(/\s+/g, " "); };
  if (way === "reorder") {
    const x = await s.shape(a), y = await s.shape(b), z = await s.shape([[0.3, 0.6], [0.45, 0.75]]);
    say("before", await names());
    say("row attributes", await (await s.row(x)).evaluate(e => [e, e.parentElement, ...e.querySelectorAll("*")].filter(n => n.draggable).map(n => `${n.tagName} draggable=${n.getAttribute("draggable")}`).join(",") || "nothing in the row is draggable"));
    const from = await (await s.row(x)).boundingBox(), to = await (await s.row(z)).boundingBox();
    await s.page.mouse.move(from.x + 60, from.y + from.height / 2); await sleep(500); await s.page.mouse.down(); await sleep(300);
    await s.page.mouse.move(to.x + 60, to.y + to.height * 0.85, { steps: 20 }); await sleep(800); await shot("during"); await s.page.mouse.up(); await sleep(4000); await shot("after");
    say("after a slow mouse drag", await names());
  } else if (way === "snap") {
    const x = await s.shape(a); await s.shape([[0.62, 0.55], [0.72, 0.7]]);
    say("two shapes", await names()); await shot("two");
    await s.tool("selectDirect", "v"); await s.drag([0.67, 0.625], [0.35, 0.625], { offset: [3, 0] }); await sleep(3000); await shot("dropped");
    const d = await s.doc(); say("boxes", JSON.stringify(d.layers.map(l => [l.transform.x + l.rect.x, l.transform.y + l.rect.y])));
  } else if (way === "group") {
    await s.shape(a); await s.shape(b); await s.key(`${mod}+a`); say("select all", await status());
    await s.key(`${mod}+g`); await sleep(3000); say("after Cmd+G", await status(), await names()); await shot("grouped");
    await s.key(`${mod}+Shift+g`); await sleep(3000); say("after Cmd+Shift+G", await status(), await names());
    await s.key("Escape"); await sleep(1500); say("after Escape", await status()); await s.key(`${mod}+Shift+g`); await sleep(3000); say("Cmd+Shift+G again", await names()); await shot("ungrouped");
  } else if (way === "rename") {
    const id = await s.shape(a); await (await s.row(id)).click(); await sleep(1500);
    const focus = () => s.page.evaluate(() => `${document.activeElement?.tagName} ${document.activeElement?.id} ${document.activeElement?.value ?? ""}`);
    await s.page.keyboard.press("F2"); await sleep(2000); say("after F2 focus", await focus()); await shot("f2");
    await s.page.keyboard.press(`${mod}+a`); await s.page.keyboard.type("Fenster", { delay: 150 }); await sleep(1000); say("typed, focus", await focus()); await shot("typed");
    await s.page.keyboard.press("Enter"); await sleep(3000); say("name", (await s.doc()).layers.map(l => l.name).join(",")); await shot("end");
  } else {
    const id = await s.shape(a); await s.pick(id); await sleep(2000);
    say("toggle ids", await s.page.locator('[id*="drawing-inspector.visible"],[id*="drawing-inspector.locked"]').evaluateAll(l => l.map(e => `${e.id.split("/").pop()} ${e.tagName} visible=${e.checkVisibility()}`).join(" | ")));
  }
};
