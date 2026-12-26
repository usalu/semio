/** 🧱️ OBJ files of many separate boxes through Import CAD File: how many arrive, how long it takes, what is said, whether the editor still answers, one undo and a reload.
 * usage: many-import-run.mjs <url> [counts=200,300,400,500,600]; ONEBODY=1 writes all boxes as parts of one object, which must arrive as one */
import { close, session, sleep } from "./checks-lib.mjs";

const [url, counts = "200,300,400,500,600"] = process.argv.slice(2);
const boxes = n => {
  const lines = [];
  for (let i = 0; i < n; i++) {
    const x = (i % 25) * 2, y = -8 - Math.floor(i / 25) * 2, b = i * 8;
    if (!process.env.ONEBODY || !i) lines.push(process.env.ONEBODY ? "o body" : `o box_${i + 1}`);
    for (const [dx, dy, dz] of [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]) lines.push(`v ${x + dx} ${y + dy} ${dz}`);
    for (const face of [[1, 4, 3, 2], [5, 6, 7, 8], [1, 2, 6, 5], [2, 3, 7, 6], [3, 4, 8, 7], [4, 1, 5, 8]]) lines.push(`f ${face.map(v => v + b).join(" ")}`);
  }
  return Buffer.from(lines.join("\n") + "\n");
};
for (const n of counts.split(",").map(Number)) {
  const expected = process.env.ONEBODY ? 1 : n;
  const s = await session(url), { page } = s;
  try {
    await s.open();
    const before = await s.count(), buffer = boxes(n);
    const search = page.locator("#cad-play-shape").getByPlaceholder("Search entries");
    if (!await search.isVisible().catch(() => false)) await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click();
    await search.fill("port"); await sleep(600);
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 20000 }), page.getByRole("button", { name: "Import CAD File" }).click()]);
    await s.said(); s.logs.length = 0;
    const t0 = Date.now(); await chooser.setFiles({ name: `boxes-${n}.obj`, mimeType: "model/obj", buffer });
    let got = before, said = "", stopped = null;
    for (; Date.now() - t0 < 300000; await sleep(1000)) {
      got = await s.count().catch(() => -1); said += " " + await s.said(); stopped = await s.stopped().catch(e => String(e).slice(0, 80));
      if (got !== before && got >= 0) break;
      if ((stopped && !/has not answered/.test(stopped)) || /could not|nicht|refus|too many|limit|restarted|neu gestartet/i.test(said)) { await sleep(6000); said += " " + await s.said(); got = await s.count().catch(() => -1); break; }
    }
    await sleep(3000); got = await s.count().catch(() => got);
    console.log(`${n} boxes (${(buffer.length / 1024).toFixed(0)} KB): ${got - before} arrived after ${((Date.now() - t0) / 1000).toFixed(0)} s; stopped: ${stopped ?? "no"}`);
    console.log("   said:", said.replace(/\s+/g, " ").replace(/Loading semio · CAD[^|]*/g, "").slice(0, 420)); console.log("   log:", [...new Set(s.logs)].slice(-3).join(" ; ").slice(0, 420));
    if (got === before + expected) {
      await s.settle(); await page.mouse.click(680, 250); await page.keyboard.press("Meta+z"); console.log("   one undo removes all:", !!await s.until(l => l.length === before, 60000));
      await page.keyboard.press("Meta+Shift+z"); console.log("   redo:", !!await s.until(l => l.length === got, 60000)); await sleep(5000); const t1 = Date.now(); await page.reload(); await s.load(); console.log("   reload whole:", !!await s.until(l => l.length === got, 180000), ((Date.now() - t1) / 1000).toFixed(0) + " s");
    }
  } catch (error) { console.log(`${n}: ${String(error).slice(0, 200)}`); }
  await s.close();
}
await close();
