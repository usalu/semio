/** 🔬️ After an erase stroke: is draw stuck, or only the export? */
export default async (s, { a }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const banners = async () => (await s.page.locator('[role="alert"],[role="status"]').allInnerTexts().catch(() => [])).join("|").replace(/\s+/g, " ").slice(0, 300);
  const layers = async () => (await s.page.locator('[role="treeitem"][id^="panel:framework.panel.artifact/"]').allInnerTexts()).join("/").replace(/\s+/g, " ");
  const shot = name => s.page.screenshot({ path: `${s.folder}/${name}.png` });
  await s.tool("brush", "k");
  const [start, ...rest] = s.stroke;
  await s.page.mouse.move(...await s.at(start)); await s.page.mouse.down(); for (const p of rest) await s.page.mouse.move(...await s.at(p), { steps: 4 }); await s.page.mouse.up();
  await sleep(2000); console.log("[erase] stroke drawn", await layers()); await shot("1-brush");
  await s.tool("eraser", "e"); await s.drag([0.68, 0.55], [0.68, 0.85]);
  for (const ms of [1000, 5000, 15000]) { await sleep(ms); console.log(`[erase] +${ms}`, "banners=", await banners(), "rows=", await layers()); await shot(`2-after${ms}`); }
  await s.tool("shapeRect", "r"); await s.drag([0.3, 0.3], [0.45, 0.5]); await sleep(5000);
  console.log("[erase] drew a rectangle after erasing: rows=", await layers(), "banners=", await banners()); await shot("3-rect");
  try { const d = await s.doc(); console.log("[erase] export ok", d.layers.map(l => `${l.kind}${l.segments ? l.segments.length : ""}`).join(",")); } catch (e) { console.log("[erase] export failed", e.message.split("\n")[0]); }
  console.log("[erase] banners at end", await banners()); await shot("4-end");
  console.log("[erase] html", JSON.stringify(await s.page.evaluate(() => [...document.querySelectorAll("*")].filter(e => [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.includes("[object"))).map(e => `${e.outerHTML.slice(0, 300)} IN ${e.parentElement.outerHTML.slice(0, 300)} visible=${e.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })} rect=${JSON.stringify(e.getBoundingClientRect())}`))));
};
