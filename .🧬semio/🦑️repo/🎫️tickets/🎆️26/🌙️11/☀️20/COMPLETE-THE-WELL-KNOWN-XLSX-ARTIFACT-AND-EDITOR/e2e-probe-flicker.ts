import {readFileSync} from "node:fs";
import {join} from "node:path";
import {session} from "./e2e-harness.ts";
const s = await session("en", "http://127.0.0.1:6072/", join(import.meta.dir, "🗑️generated/e2e/probe-flicker")), {page} = s;
const lines: string[] = [], head: string[] = [];
page.on("console", m => { const t = m.text(); if (t.startsWith("TW")) { lines.push(t.slice(0, 700)); if (head.length < 80) head.push(t.slice(0, 700)); } });
await page.route(/tree-windows/, async route => {
  const res = await route.fetch(); let body = await res.text();
  body = body.replace("const served = treeWindowServedRequestsV1(containers, viewportHeight, servedRef.current);", 'console.log("TWCONT " + JSON.stringify(containers.map(c => ({k: c.key.slice(-40), t: c.total, o: c.offset, l: c.length, top: c.top, h: c.height}))) + " vh=" + viewportHeight); const served = treeWindowServedRequestsV1(containers, viewportHeight, servedRef.current);');
  body = body.replace("reporter?.publish(sourceRef.current, requests, viewportRows);", 'console.log("TWPUB " + JSON.stringify(requests.map(r => ({k: r.nodeKey.slice(-40), o: r.offset, n: r.rows}))) + " vr=" + viewportRows); reporter?.publish(sourceRef.current, requests, viewportRows);');
  await route.fulfill({response: res, body});
});
try {
  await s.boot();
  const r = await s.openViaPicker(new Uint8Array(readFileSync(process.env.PROBE_ABS!)), "Big.xlsx");
  console.log("OPENED", JSON.stringify(r.opened));
  await page.waitForTimeout(Number(process.env.PROBE_WAIT ?? 25_000));
  if (process.env.PROBE_HEAD) console.log("HEAD\n" + head.join("\n"));
  lines.length = 0;
  await page.waitForTimeout(4_000);
  console.log("LINES", lines.length); console.log(lines.slice(0, 30).join("\n"));
} finally { await s.browser.close(); }
