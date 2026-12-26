/** 👥 A document drawn in one tab, continued in a new tab (a new author) and opened again: does it open whole, and how fast? One browser context, so the stored documents stay and the tab's own storage is new.
 * usage: two-authors-run.mjs <url> [first,second pairs = 40:10,120:30] ; SAME=1 keeps the author, as the control */
import { close, session, shape, sleep } from "./checks-lib.mjs";
const [url, pairs = "40:10,120:30"] = process.argv.slice(2);
for (const pair of pairs.split(",")) {
  const [first, second] = pair.split(":").map(Number);
  const s = await session(url), said = [];
  s.context.on("console", m => { if (["error", "warning"].includes(m.type())) said.push(m.text().slice(0, 900)); });
  const drawIn = async (page, n) => {
    const count = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").length, shape);
    let made = 0;
    for (let i = 0; i < n; i++) {
      const had = await count(); await page.keyboard.press("Shift+B"); await sleep(250); const x = 60 + (i * 37) % 170, y = 310 + (i % 3) * 12;
      for (const [a, b] of [[x, y], [x + 55, y + 22], [x + 55, y - 40]]) { await page.mouse.click(a, b); await sleep(120); }
      for (const t = Date.now(); Date.now() - t < 8000 && await count() === had; await sleep(60)); if (await count() > had) made++; else { await page.keyboard.press("Escape"); await page.keyboard.press("Escape"); }
      if (i % 10 === 9) { await page.keyboard.press("Meta+z"); await sleep(900); await page.keyboard.press("Meta+Shift+z"); await sleep(900); }
    }
    await sleep(4000); return [made, await count()];
  };
  const opened = async (page, n) => { const t0 = Date.now(); for (; Date.now() - t0 < 150000; await sleep(300)) { const st = await page.evaluate(sel => ({ n: JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").length, bad: /could not be opened completely|nicht vollst/.test(document.body.innerText) }), shape); if (st.bad) return `NOT OPENED after ${Math.round((Date.now() - t0) / 1000)} s: ${said.filter(l => /document-load|stood still|hydrat|incomplete|fault/i.test(l)).slice(-2).join(" ; ").slice(0, 700)}`; if (st.n >= n) return `whole after ${((Date.now() - t0) / 1000).toFixed(1)} s`; } return "NOT OPENED in 150 s"; };
  await s.open();
  const [a, n1] = await drawIn(s.page, first);
  let page = s.page;
  if (process.env.SAME) await page.reload(); else { page = await s.context.newPage(); await s.page.close(); await page.goto(url); }
  console.log(`${pair}: ${a} drawn, ${n1} objects | ${process.env.SAME ? "same tab" : "new tab"}: ${await opened(page, n1)}`); await sleep(3000);
  const [b, n2] = await drawIn(page, second);
  let last = page; if (process.env.SAME) await page.reload(); else { last = await s.context.newPage(); await page.close(); await last.goto(url); }
  console.log(`   ${b} more, ${n2} objects | opened again: ${await opened(last, n2)}`);
  await s.context.close();
}
await close();
