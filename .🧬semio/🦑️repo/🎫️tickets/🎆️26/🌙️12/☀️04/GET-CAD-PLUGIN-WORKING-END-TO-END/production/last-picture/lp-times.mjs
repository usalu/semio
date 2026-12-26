import { open, summary, sleep, S } from "./lp-run.mjs";
const [name, profile] = process.argv.slice(2);
const s = await open(name, profile || null);
await s.page.goto(s.url);
await s.loaded(profile ? 30 : 5);
if (!profile) {
  await sleep(3000);
  for (let i = 0; i < 5; i++) {
    await s.page.keyboard.press("Shift+B"); await sleep(600);
    const x = 70 + i * 40, y = 320;
    for (const [a, b] of [[x, y], [x + 55, y + 22], [x + 55, y - 40]]) { await s.page.mouse.click(a, b); await sleep(600); }
    await sleep(800);
  }
  console.log("objects per window", JSON.stringify(await s.real()));
}
const kept = await s.kept();
console.log(name, "first opening, picture kept after ms", kept.ms, JSON.stringify(kept.r));
await sleep(3000);
await s.page.screenshot({ path: `${S}/lp-${name}-before.png` });
for (const run of [1, 2]) {
  await s.page.goto("about:blank");
  await s.page.goto(s.url);
  await s.page.waitForSelector("[data-semio-last-picture] .semio-world-3d-host[data-instances-json]", { timeout: 30000 }).catch(() => console.log("no picture"));
  await sleep(2500);
  await s.page.screenshot({ path: `${S}/lp-${name}-picture.png` });
  await s.loaded(profile ? 30 : 5);
  await sleep(2500);
  await s.page.screenshot({ path: `${S}/lp-${name}-after.png` });
  console.log(name, "run", run, JSON.stringify(summary(await s.page.evaluate(() => window.__t))));
}
console.log(s.logs.filter((l) => /pageerror|last picture|Error/.test(l)).slice(0, 8));
await s.context.close();
