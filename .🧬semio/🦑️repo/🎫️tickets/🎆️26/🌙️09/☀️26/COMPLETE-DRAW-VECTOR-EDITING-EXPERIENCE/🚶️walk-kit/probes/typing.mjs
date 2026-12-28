/** ⌨️ Typing at once after something opened or was chosen: where do the keys land? Each case says the target, the Search box and the document. */
export default async (s, { a, mod, all }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const say = text => console.log(`[typing] ${text}`);
  const search = () => s.page.evaluate(() => [...document.querySelectorAll('input[id="drawing-canvas-engagement"], [id*="engagement"] input, input[id*="engagement"]')].filter(e => e.checkVisibility()).map(e => e.value).join("/"));
  const focus = () => s.page.evaluate(() => `${document.activeElement?.tagName} ${document.activeElement?.id.split("/").pop() ?? ""} value=${document.activeElement?.value ?? ""}`);
  const doc = async () => { const d = await s.doc(); await s.shut(); return d; };
  const layers = async () => all(await doc());
  const clear = async () => { await s.surface.focus(); await s.page.keyboard.press("Escape"); await sleep(800); };
  const rect = await s.shape(a);
  const report = async (label, extra) => { say(`${label}: ${extra} | search="${await search()}" | focus ${await focus()}`); await s.page.screenshot({ path: `${s.folder}/${label.replace(/\W+/g, "-")}.png` }); };
  for (const wait of [0, 500]) {
    await (await s.row(rect)).click(); await sleep(1500);
    await s.page.keyboard.press("F2"); await sleep(wait); await s.page.keyboard.type("Wand", { delay: 80 }); await sleep(500); await s.page.keyboard.press("Enter"); await sleep(2500);
    await report(`F2 then type after ${wait} ms`, `name="${(await layers()).find(l => l.id === rect)?.name}" layers=${(await layers()).length}`); await clear();
  }
  for (const [label, id] of [["number field", "setX.input"], ["colour field", "fillColor.input"], ["name field", "name.input"]]) {
    await s.pick(rect); await sleep(1500);
    const input = await s.inspector(id); await input.click(); await s.page.keyboard.press(`${mod}+a`); await s.page.keyboard.type(id === "setX.input" ? "123" : id === "name.input" ? "Dach" : "#c02080", { delay: 60 }); await s.page.keyboard.press("Tab"); await sleep(3000);
    const layer = (await layers()).find(l => l.id === rect);
    await report(`${label} typed at once`, `x=${layer && (layer.transform.x + layer.rect.x).toFixed(1)} fill=${layer?.attributes.fill?.color?.slice(0, 3).map(c => Math.round(c * 255))} name="${layer?.name}" layers=${(await layers()).length}`); await clear();
  }
  for (const [label, key] of [["tool r then Delete at once", "r"], ["tool t then letters at once", "t"]]) {
    await s.pick(rect); await sleep(1500); const before = (await layers()).length;
    await s.surface.focus(); await s.page.keyboard.press(key); await s.page.keyboard.type(key === "t" ? "vo" : "o", { delay: 30 }); await sleep(2500);
    await report(label, `layers ${before} -> ${(await layers()).length}`); await clear();
  }
  await s.tool("text", "t"); await s.click([0.3, 0.7]); await s.typeText("Haus"); await s.page.keyboard.press("Escape"); const before = (await layers()).length;
  await s.page.keyboard.press(`${mod}+a`); await s.page.keyboard.press("Delete"); await sleep(3000);
  await report("after Escape from a text, select all and Delete at once", `layers ${before} -> ${(await layers()).length}`);
  await s.page.keyboard.press(`${mod}+z`); await sleep(2500); await clear();
  await s.panel("inspection"); await s.page.locator('button[id="framework.panel.inspection"]').first().click(); await s.page.keyboard.press("r"); await sleep(1000);
  const [p, q] = [await s.at([0.6, 0.3]), await s.at([0.7, 0.45])], count = (await layers()).length;
  await s.page.mouse.move(...p); await s.page.mouse.down(); await s.page.mouse.move(...q, { steps: 8 }); await s.page.mouse.up(); await sleep(2500);
  await report("closing a panel then r and drag", `layers ${count} -> ${(await layers()).length}`);
};
