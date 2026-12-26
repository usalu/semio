/** 🎥️ Does the Shape window change its size or camera when an object is clicked, with and without a reload before? usage: view-jump-run.mjs <url> <shot prefix> */
import { close, session, shape, sleep } from "./checks-lib.mjs";
const [url, shot] = process.argv.slice(2);
for (const reload of [false, true]) {
  const s = await session(url); const { page } = s; await s.open(); await s.box(95, 320);
  if (reload) await s.reload(); await s.settle();
  const view = () => page.evaluate(sel => { const h = document.querySelector(sel), r = h.getBoundingClientRect(), c = h.querySelector("canvas").getBoundingClientRect(); return JSON.stringify({ host: [r.x, r.y, r.width, r.height].map(Math.round), canvas: [c.width, c.height].map(Math.round), camera: (h.dataset.cameraJson ?? "").slice(0, 230) }); }, shape);
  const grid = async () => { const out = []; for (let y = 262; y < 350; y += 22) { let row = ""; for (let x = 60; x < 640; x += 20) { await page.mouse.move(x, y); await sleep(14); const id = await page.evaluate(sel => JSON.parse(document.querySelector(sel).dataset.selectionJson ?? "{}").hoverTarget?.id ?? "", shape); row += id ? (id.startsWith("object-01") ? "#" : "+") : "."; } out.push(row); } return out.join("\n   "); };
  console.log("## reload:", reload); console.log("  before", await view()); console.log("   " + await grid());
  const target = (await s.snap()).find(o => o.id.startsWith("object-01")); let at;
  for (let y = 262; y < 372 && !at; y += 6) for (let x = 40; x < 640 && !at; x += 8) { await page.mouse.move(x, y); await sleep(12); if (await page.evaluate(sel => JSON.parse(document.querySelector(sel).dataset.selectionJson ?? "{}").hoverTarget?.id, shape) === target.id) at = [x + 4, y + 3]; }
  await page.screenshot({ path: `${shot}-${reload}-before.png` }); await page.mouse.click(...at); await sleep(2500);
  console.log("  clicked", at, "after ", await view()); await page.screenshot({ path: `${shot}-${reload}-after.png` }); console.log("   " + await grid());
  await s.close();
}
await close();
