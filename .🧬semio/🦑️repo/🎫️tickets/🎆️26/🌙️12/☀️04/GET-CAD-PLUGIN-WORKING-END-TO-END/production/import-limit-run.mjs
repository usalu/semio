/** 🚧️ The limit on imports: OBJ files of 99 and 101 separate boxes, and more into a document that already holds 150 imported ones. What is said, how the numbers
 * change and that a refused import leaves the document as it was. usage: import-limit-run.mjs <url>   CASES="99|101|99,51,99" (one new document per group) */
import { close, session, sleep, text } from "./checks-lib.mjs";

const url = process.argv[2];
const boxes = (n, row) => {
  const lines = [];
  for (let i = 0; i < n; i++) {
    const x = (i % 25) * 2, y = -8 - row * 14 - Math.floor(i / 25) * 2, b = i * 8;
    lines.push(`o box_${i + 1}`);
    for (const [dx, dy, dz] of [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]) lines.push(`v ${x + dx} ${y + dy} ${dz}`);
    for (const face of [[1, 4, 3, 2], [5, 6, 7, 8], [1, 2, 6, 5], [2, 3, 7, 6], [3, 4, 8, 7], [4, 1, 5, 8]]) lines.push(`f ${face.map(v => v + b).join(" ")}`);
  }
  return Buffer.from(lines.join("\n") + "\n");
};
for (const group of (process.env.CASES ?? "99|101|99,51,99").split("|")) {
  const s = await session(url), { page } = s;
  try {
    await s.open();
    await page.evaluate(() => { window.__notices = []; new MutationObserver(() => { for (const node of document.querySelectorAll("[role=alert],[role=status]")) { const said = (node.innerText ?? "").replace(/\s+/g, " ").trim(); if (/boxes-|import/i.test(said) && !window.__notices.includes(said)) window.__notices.push(said.slice(0, 400)); } }).observe(document.body, { subtree: true, childList: true, characterData: true }); });
    let row = 0;
    for (const n of group.split(",").map(Number)) {
      const before = await s.snap(); await page.evaluate(() => (window.__notices.length = 0));
      const search = page.locator("#cad-play-shape").getByPlaceholder("Search entries");
      if (!await search.isVisible().catch(() => false)) await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click();
      await search.fill("port"); await sleep(600);
      const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), page.getByRole("button", { name: "Import CAD File" }).click()]);
      const t0 = Date.now(); await chooser.setFiles({ name: `boxes-${n}-${row++}.obj`, mimeType: "model/obj", buffer: boxes(n, row) });
      let count = before.length, refused = false;
      while (Date.now() - t0 < 300000) {
        await sleep(1000); count = await s.count().catch(() => -1);
        refused = await page.evaluate(() => window.__notices.some(t => /nothing|not |more than|at most|could not|too /i.test(t)));
        if (count >= before.length + n || refused) break;
      }
      await sleep(6000);
      const after = await s.snap(), notices = await page.evaluate(() => window.__notices);
      console.log(`[${group}] ${n} boxes into ${before.length} objects: ${Math.round((Date.now() - t0) / 1000)} s, now ${after.length} (${after.length - before.length} added)${refused ? `, document unchanged: ${text(after) === text(before)}` : ""} | said: ${notices.map(t => `«${t}»`).join(" ") || "nothing"} | stopped: ${await s.stopped()}`);
      await s.settle();
    }
  } catch (error) {
    console.log(`[${group}] NOT POSSIBLE: ${error.message.split("\n")[0].slice(0, 200)}`);
  }
  await s.close();
}
await close();
