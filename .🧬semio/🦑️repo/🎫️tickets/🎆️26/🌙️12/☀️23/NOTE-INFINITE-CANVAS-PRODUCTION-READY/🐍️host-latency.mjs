/** ⏱️ Latency of gestures on the built note site: dispatches per drag, pointer up to committed, and twenty quick drags. Needs the temporary `INKPROBE` logs for dispatch counts. */
import { chromium } from "playwright";

const browser = await chromium.launch({ args: ["--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
let log = [];
page.on("console", (message) => message.text().startsWith("INKPROBE") && log.push(message.text().split(" ").slice(1)));
page.on("pageerror", (error) => console.log("pageerror", String(error).slice(0, 200)));
await page.goto("http://127.0.0.1:6081/");
await page.waitForSelector("[data-ink-block-id]", { state: "attached", timeout: 90000 });
await page.waitForTimeout(4000);
const block = page.locator('[data-ink-block-id="sample-sticky-a"]').first();
const left = () => block.evaluate((element) => parseFloat(element.style.top));
/** The committed y as the guest last projected it, whichever of React's two fiber copies is newest. */
const committed = () =>
  page.evaluate(() => {
    const root = document.querySelector('[data-surface-id*="note-composite"]');
    let fiber = root[Object.keys(root).find((key) => key.startsWith("__reactFiber$"))];
    while (fiber && !fiber.memoizedProps?.node?.inkCanvas) fiber = fiber.return;
    const read = (copy) => JSON.parse(copy.memoizedProps.node.inkCanvas.documentJson).blocks.find((entry) => entry.id === "sample-sticky-a").y;
    return [read(fiber), fiber.alternate ? read(fiber.alternate) : null];
  });
const drag = async (dy, steps) => {
  const at = await block.boundingBox();
  await page.mouse.move(at.x + 20, at.y + 20);
  await page.mouse.down();
  await page.mouse.move(at.x + 20, at.y + 20 + dy, { steps });
  await page.mouse.up();
};

const times = [];
const counts = [];
const turns = [];
for (let round = 0; round < 5; round++) {
  log = [];
  await drag(round % 2 ? -40 : 40, 30);
  const up = await page.evaluate(() => performance.now());
  const want = await left();
  let at = null;
  while (at === null && (await page.evaluate(() => performance.now())) - up < 15000) {
    if ((await committed()).some((value) => value !== null && Math.abs(value - want) < 0.01)) at = (await page.evaluate(() => performance.now())) - up;
    else await page.waitForTimeout(10);
  }
  times.push(at === null ? "never" : Math.round(at));
  await page.waitForTimeout(2500);
  counts.push(`${log.filter((entry) => entry[0] === "stream").length} stream + ${log.filter((entry) => entry[0] === "commit").length} commit`);
  const done = log.filter((entry) => entry[0] === "done");
  turns.push(done.map((entry) => `${entry[1]} ${entry[3] - entry[2]}`).join(", "));
}
console.log("dispatches per drag:", counts.join(" | "));
console.log("dispatch round trip ms per drag:", turns.join(" | "));
console.log("pointer up to committed scene ms:", times.join(", "));

log = [];
const start = await left();
const seen = [];
for (let round = 0; round < 20; round++) {
  await drag(round % 2 ? -40 : 40, 4);
  seen.push(await left());
}
const last = await left();
const up = await page.evaluate(() => performance.now());
let settled = null;
while (settled === null && (await page.evaluate(() => performance.now())) - up < 30000) {
  if (log.filter((entry) => entry[0] === "done" && entry[1] === "commit").length >= 20) settled = (await page.evaluate(() => performance.now())) - up;
  else await page.waitForTimeout(20);
}
const samples = [];
for (let i = 0; i < 40; i++) {
  samples.push(await left());
  await page.waitForTimeout(100);
}
const jumps = samples.filter((value) => Math.abs(value - last) > 0.01).length;
console.log(`20 quick drags: ${log.filter((entry) => entry[0] === "stream").length} stream + ${log.filter((entry) => entry[0] === "commit").length} commit, last commit done ${settled === null ? "never" : Math.round(settled)} ms after the last release`);
console.log(`positions after each drag: ${seen.map(Math.round).join(" ")}; start ${Math.round(start)}, end ${Math.round(last)}, 4 s later ${Math.round(await left())}, samples away from the end: ${jumps}`);
console.log("guest and view agree:", (await committed()).map((value) => value && Math.round(value)).join(" / "), Math.round(await left()));
await page.keyboard.press(process.platform === "darwin" ? "Meta+z" : "Control+z");
await page.waitForTimeout(1500);
console.log("after one undo:", Math.round(await left()), "expected", Math.round(seen.at(-2)));
await browser.close();
