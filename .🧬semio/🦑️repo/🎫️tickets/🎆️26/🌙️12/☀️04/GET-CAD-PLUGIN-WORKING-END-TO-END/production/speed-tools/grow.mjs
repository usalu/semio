// usage: node grow.mjs <profile> <new profile> <objects>   draws boxes into a clone of a saved profile until it holds that
// many objects (MAP and MAP_ORIGIN choose the server, as in lib.mjs; the address is MAP_ORIGIN).
import { open, sleep } from "./lib.mjs";
import { execSync } from "node:child_process";
const [from, to, wanted] = process.argv.slice(2);
execSync(`rm -rf grow-profile; cp -cR '${from}' grow-profile; rm -rf grow-profile/Default/Cache 'grow-profile/Default/Code Cache' grow-profile/Singleton*`);
const s = await open("./grow-profile", `http://${process.env.MAP_ORIGIN ?? "127.0.0.1:8788"}/`);
let n = await s.count();
for (;;) { await sleep(5000); const m = await s.count(); if (m === n && m > 15) break; n = m; }
let i = 0, lost = 0;
while (n < Number(wanted) && lost <= 15) {
  i++;
  const x = 60 + (i % 9) * 14, y = 320 + (Math.floor(i / 9) % 6) * 8;
  await s.page.keyboard.press("Shift+B");
  await sleep(30);
  for (const [a, b] of [[x, y], [x + 80, y + 30], [x + 80, y - 40]]) { await s.page.mouse.move(a, b); await sleep(10); await s.page.mouse.down(); await sleep(10); await s.page.mouse.up(); await sleep(10); }
  if ((await s.until((c) => c > n, 15000)) < 0) { lost++; for (let k = 0; k < 3; k++) await s.page.keyboard.press("Escape"); await sleep(800); }
  n = await s.count();
  if (n % 25 === 0) console.log("at", n, "lost", lost);
}
await sleep(6000);
await s.context.close();
execSync(`rm -rf '${to}'; mv grow-profile '${to}'`);
console.log("saved", n, "objects, lost", lost);
