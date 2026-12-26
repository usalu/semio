/** 📦️ Boxes whose third (height) click makes nothing: per click what the page sent (working-plane point, revision), the tool step before and after,
 * and, for a failure, what the person sees and whether a second click works. usage: box-height-run.mjs <url> <crowded|free> <spacing ms> [boxes]

 * "crowded" keeps every click inside the Shape window (its drawing ends at y 436) and puts the second one where the prompt strip lies.
 * The pointer points are logged by rewriting the dispatch calls of the served script, so no build carries the logging. SHOT=<prefix> */
import { check, close, sleep, shape } from "./checks-lib.mjs";

const [url, ground = "crowded", spacing = "600", boxes = "30"] = process.argv.slice(2);
const rest = Number(spacing);
await check(url, `${ground} ${rest} ms`, async s => {
  let wrapped = 0;
  await s.context.route("**/*.js", async route => {
    const response = await route.fetch(), body = await response.text();
    const next = body.replace(/"worldPointer(Down|Up|Move)",\{pane:([^{}]*?),\.\.\.([\w$]+)\}/g, (_all, kind, pane, pointer) => (wrapped++, `"worldPointer${kind}",(console.warn("PTR ${kind} "+JSON.stringify([${pointer}.position,${pointer}.revision])),{pane:${pane},...${pointer}})`));
    await route.fulfill({ response, body: next });
  });
  const sent = [];
  s.page.on("console", m => { if (m.text().startsWith("PTR ")) sent.push(m.text().slice(4, 160)); });
  await s.open();
  const step = async () => (await s.step()).replace("Step: ", "");
  const click = async (x, y) => {
    await s.page.mouse.move(x, y); await sleep(rest);
    const before = await step(); sent.length = 0;
    await s.page.mouse.down(); await sleep(20); await s.page.mouse.up(); await sleep(rest);
    const pointer = sent.filter(line => !line.startsWith("Move"));
    return { at: [x, y], before, after: await step(), sent: pointer.length ? pointer.join(" ; ") : "NOTHING SENT" };
  };
  const failures = [], lostClicks = [];
  for (let k = 0; k < Number(boxes); k++) {
    const [x, y] = ground === "free" ? [70 + (k % 3) * 14, 385 + (k % 2) * 6] : [80 + (k % 9) * 14, 340 + (k % 10) * 6];
    const count = await s.count();
    await s.page.keyboard.press("Shift+B"); await sleep(800);
    const clicks = [await click(x, y), await click(x + 80, y + 30), await click(x + 80, y - 40)];
    const made = !!await s.until(state => state.length === count + 1, 12000);
    lostClicks.push(...clicks.filter(c => c.sent === "NOTHING SENT").map(c => ({ box: k, ...c })));
    if (!made) {
      await sleep(2000);
      const said = await s.said(), seen = await step();
      if (process.env.SHOT) await s.page.screenshot({ path: `${process.env.SHOT}-${ground}-${rest}-${k}.png` });
      const again = await click(x + 80, y - 60);
      const second = !!await s.until(state => state.length === count + 1, 8000);
      failures.push({ box: k, objects: count, clicks, said, step: seen, secondClick: second ? "made the box" : `nothing; step ${again.after}; sent ${again.sent}` });
      await s.settle();
    }
    if (ground === "free" && await s.count() === count + 1) { await s.page.keyboard.press("Meta+z"); await s.until(state => state.length === count, 8000); }
    await sleep(300);
  }
  for (const failure of failures.slice(0, 4)) console.log(JSON.stringify(failure));
  for (const lost of lostClicks.slice(0, 4)) console.log("no pointer sent:", JSON.stringify(lost));
  return `${wrapped ? "" : "THE LOGGING DID NOT ATTACH; "}${boxes} boxes, ${failures.length} not created (second click made ${failures.filter(f => f.secondClick === "made the box").length}), ${lostClicks.length} clicks sent nothing, ${await s.count()} objects at the end`;
});
await close();
