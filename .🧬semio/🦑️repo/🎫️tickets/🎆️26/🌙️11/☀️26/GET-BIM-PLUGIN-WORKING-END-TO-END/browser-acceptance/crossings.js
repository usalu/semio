// ⏱️ A step for session.ts: every crossing between shell and plugin worker during edits, split into sending, guest, drive waits, reply and shell time in between; and the bytes of each view state field of the commands.
await page.addInitScript(() => {
  const post = Worker.prototype.postMessage, seen = new WeakSet(), open = new Map();
  window.__x = []; window.__inv = [];
  const epoch = () => performance.timeOrigin + performance.now();
  const size = (v, d = 0) => v instanceof Uint8Array ? v.byteLength : v instanceof ArrayBuffer ? v.byteLength : v && typeof v === "object" && d < 7 ? Object.values(v).reduce((s, x) => s + size(x, d + 1), 0) : 0;
  Worker.prototype.postMessage = function (m, ...r) {
    if (m && typeof m === "object" && m.requestId !== undefined) {
      if (!seen.has(this)) { seen.add(this); this.addEventListener("message", (e) => {
        const d = e.data, row = d && open.get(d.requestId); if (!row) return; open.delete(d.requestId);
        row.got = performance.timeOrigin + e.timeStamp; const t = d.timings ?? {}; row.t = { ...t }; const v = d.result ?? d.value ?? d.payload ?? {}; row.patches = v.uiPatches?.length ?? 0; row.effects = v.effects?.length ?? 0; row.status = t.status ?? v.status?.tag; row.replyBytes = size(v); row.keys ??= Object.keys(d);
      }); }
      const row = { at: epoch(), type: m.type ?? m.kind, kinds: (m.events ?? []).map((x) => x.kind).join("+"), bytes: size(m), page: m.commandPage ? size(m.commandPage) : 0 };
      open.set(m.requestId, row); window.__x.push(row);
    }
    return post.call(this, m, ...r);
  };
});
await page.route((u) => decodeURIComponent(u.href).includes("invocation-frames/🟦️.ts"), async (r) => {
  const a = await r.fetch(); const t = await a.text(), mark = 'const packed = encodePackValue(command);';
  globalThis.patched = t.includes(mark);
  await r.fulfill({ response: a, body: t.replace(mark, `${mark} globalThis.__inv?.push({ action: String(actionId), command: packed.byteLength, view: encodePackValue(viewContextWireValue(viewState)).byteLength, fields: Object.fromEntries(Object.entries(viewState ?? {}).filter(([, v]) => v !== undefined).map(([k, v]) => [k, encodePackValue(viewContextWireValue({ [k]: v })).byteLength])) });`) });
});
await page.goto("http://127.0.0.1:6320/", { waitUntil: "domcontentloaded", timeout: 60000 }); await driver.ready(); await page.waitForTimeout(3000);
const vis = () => page.getByText("Add Material", { exact: true }).first().isVisible().catch(() => false);
if (!(await vis())) { await page.locator('[id="framework.panel.catalogue"]').first().click(); await page.waitForTimeout(900); } if (!(await vis())) { await page.locator('[id="bim.panel.library"]').first().click(); await page.waitForTimeout(900); }
const mats = () => page.evaluate(() => [...document.querySelectorAll("[role=treeitem]")].filter((e) => /^Material \d/.test(e.innerText.trim())).length);
const ann = () => page.evaluate(() => [...document.querySelectorAll('[data-slot="window-tool-announcement"]')].map((e) => e.textContent.trim()).filter(Boolean).join("|"));
const all = {}; let first = true;
const run = async (label, read, act) => {
  const b = await read(); await page.evaluate(() => { window.__x.length = 0; window.__inv.length = 0; window.__t0 = performance.timeOrigin + performance.now(); }); const t = Date.now(); await act(); while ((await read()) === b && Date.now() - t < 3000) await page.waitForTimeout(5); const seen = Date.now() - t; await page.waitForTimeout(900);
  const r = await page.evaluate(() => ({ x: window.__x, inv: window.__inv, t0: window.__t0 }));
  if (first) { first = false; log("patched", globalThis.patched, "sample", JSON.stringify(r.x[0]).slice(0, 700)); }
  (all[label] ??= []).push({ seen, ...r });
};
for (let i = 0; i < 6; i++) await run("add", mats, () => page.getByText("Add Material", { exact: true }).first().click());
const box = await driver.surface("plan").boundingBox(); await page.mouse.click(box.x + 400, box.y + 300); await page.waitForTimeout(900);
for (let i = 0; i < 5; i++) await run("undo", mats, () => page.keyboard.press("ControlOrMeta+z"));
await page.keyboard.press("m"); await page.waitForTimeout(900); for (let i = 0; i < 10; i++) await run("key", ann, () => page.keyboard.press(["c", "w", "s", "d"][i % 4]));
await Bun.write(driver.out + "/crossings.json", JSON.stringify(all)); log("written", Object.entries(all).map(([k, v]) => k + ":" + v.map((x) => x.seen).join(",")).join(" "));
