/** 🎯️ Two clicks on one point while drawing a box: what the prompt says and how large the base becomes. usage: same-point-run.mjs <url> */
import { close, session, sleep } from "./checks-lib.mjs";
const s = await session(process.argv[2]);
await s.open();
const prompt = () => s.page.evaluate(() => [...document.querySelectorAll("#cad-play-shape [data-slot^='window-tool']")].map(e => e.innerText.replace(/\s+/g, " ")).filter((t, i, all) => t && all.indexOf(t) === i).join(" | ").slice(0, 260));
for (const [x, y] of [[120, 330], [150, 345], [90, 360]]) {
  await s.settle(); const before = new Set((await s.snap()).map(o => o.id)); await s.page.keyboard.press("Shift+B"); await sleep(500);
  await s.click(x, y); await sleep(400); await s.click(x, y); await sleep(500); console.log(`${x},${y} twice:`, await prompt());
  await s.click(x + 40, y - 60); await sleep(1500);
  const made = await s.page.evaluate(([sel, known]) => { const h = document.querySelector(sel); const meshes = JSON.parse(h.dataset.meshesJson ?? "[]"); return JSON.parse(h.dataset.instancesJson).filter(i => !known.includes(i.id)).map(i => { const m = meshes.find(m => m.id === i.meshId || m.id === i.mesh); return { position: i.position, scale: i.scale, bounds: i.bounds ?? m?.bounds ?? null }; }); }, ["#cad-play-shape .semio-world-3d-host", [...before]]);
  console.log("  made:", JSON.stringify(made).slice(0, 300));
}
await close();
