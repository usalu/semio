import { open, sleep, S } from "./lp-run.mjs";
import { writeFileSync } from "node:fs";
const s = await open("flash", "/Users/ueli/.sbc/saved-sessions/edits150-v6");
const { page, context } = s;
await page.goto(s.url); await s.loaded(100); console.log("kept", JSON.stringify((await s.kept()).r)); await sleep(2000);
await page.goto("about:blank"); await page.goto(s.url);
await page.waitForSelector("[data-semio-last-picture] .semio-world-3d-host[data-instances-json]", { timeout: 20000 });
await sleep(1500);
const cdp = await context.newCDPSession(page);
const frames = [];
cdp.on("Page.screencastFrame", (f) => { frames.push(f.data); cdp.send("Page.screencastFrameAck", { sessionId: f.sessionId }).catch(() => {}); });
await page.screenshot().then((png) => frames.push(png.toString("base64")));
await cdp.send("Page.startScreencast", { format: "png", everyNthFrame: 1 });
await s.loaded(100); await sleep(2500);
await cdp.send("Page.stopScreencast");
frames.push((await page.screenshot()).toString("base64"));
const blank = await context.newPage();
const regions = { shape: [40, 150, 560, 250], energy: [740, 200, 500, 200], building: [40, 545, 560, 250], structure: [740, 545, 500, 250] };
await blank.evaluate(() => { window.__c = document.createElement("canvas"); window.__c.width = 1400; window.__c.height = 900; window.__first = null; });
const out = [];
console.log("frames captured", frames.length);
for (let n = 0; n < frames.length; n++) {
  const row = await blank.evaluate(async ([data, regions]) => {
    const i = await new Promise((done) => { const i = new Image(); i.onload = () => done(i); i.src = "data:image/png;base64," + data; });
    const g = window.__c.getContext("2d", { willReadFrequently: true });
    g.drawImage(i, 0, 0, 1400, 900);
    const now = Object.fromEntries(Object.entries(regions).map(([k, r]) => [k, g.getImageData(...r).data]));
    const first = (window.__first ??= now);
    return Object.fromEntries(Object.keys(regions).map((k) => { let c = 0; for (let i = 0; i < now[k].length; i += 4) if (Math.abs(now[k][i] - first[k][i]) + Math.abs(now[k][i + 1] - first[k][i + 1]) + Math.abs(now[k][i + 2] - first[k][i + 2]) > 18) c++; return [k, +(100 * c / (now[k].length / 4)).toFixed(2)]; }));
  }, [frames[n], regions]);
  if (n > 0) out.push(row);
}
const worst = {};
for (const row of out) for (const [k, v] of Object.entries(row)) worst[k] = Math.max(worst[k] ?? 0, v);
console.log("frames", frames.length, "worst % of pixels changed against the picture:", JSON.stringify(worst), "| final:", JSON.stringify(out.at(-1)));
for (const [n, row] of out.entries()) if (Math.max(...Object.values(row)) > 0.5) { console.log("frame", n + 1, JSON.stringify(row)); writeFileSync(`${S}/lp-flash-${n + 1}.png`, Buffer.from(frames[n + 1], "base64")); if (n > 3) break; }
writeFileSync(`${S}/lp-flash-first.png`, Buffer.from(frames[0], "base64"));
writeFileSync(`${S}/lp-flash-last.png`, Buffer.from(frames.at(-1), "base64"));
// keyboard orbit on a focused picture window
await page.goto("about:blank"); await page.goto(s.url);
await page.waitForSelector("[data-semio-last-picture] .semio-world-3d-host[data-instances-json]", { timeout: 20000 });
await sleep(800);
const cam = () => page.evaluate(() => document.querySelector("[data-semio-last-picture-window=cad-play-shape] .semio-world-3d-host").dataset.viewportCameraJson);
await page.locator("[data-semio-last-picture-window=cad-play-shape] .semio-world-3d-host").focus();
const before = await cam(); await page.keyboard.press("ArrowLeft"); await sleep(600);
console.log("arrow key orbits the focused picture window:", before !== (await cam()), "| notice:", JSON.stringify(await page.evaluate(() => document.querySelector("[data-semio-last-picture-notice]").textContent)));
await context.close();
