await h.start();
const t = Date.now(); while (Date.now() - t < 90000) { const s = await h.text(); if (!s.includes("Cancel opening")) break; await h.sleep(500); }
await h.sleep(1500);
await page.getByRole("button", { name: /Add box/i }).first().click(); await h.sleep(8000); await h.shot("capture-box");
return page.evaluate(async () => {
  const find = (bytes) => { const out = []; for (let i = 0; i + 12 < bytes.length; i++) if (bytes[i] === 1 && bytes[i + 1] === 0x47) { let j = i + 2, n = 0, s = 0; while (j < bytes.length) { const b = bytes[j++]; n += (b & 127) * 2 ** s; s += 7; if (!(b & 128)) break; } if (bytes[j] === 123 && j + n <= bytes.length) out.push({ at: i, payload: n, head: [...bytes.slice(i, i + 32)].map((v) => v.toString(16).padStart(2, "0")).join(" "), text: new TextDecoder().decode(bytes.slice(j, j + Math.min(n, 160))) }); } return out; };
  const report = [];
  for (const { name } of await indexedDB.databases()) {
    const db = await new Promise((ok, no) => { const r = indexedDB.open(name); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
    for (const store of db.objectStoreNames) {
      const os = () => db.transaction(store).objectStore(store);
      const ask = (r) => new Promise((ok) => { r.onsuccess = () => ok(r.result); });
      const keys = await ask(os().getAllKeys()), values = await ask(os().getAll());
      values.forEach((value, index) => {
        const walk = async (v, path) => {
          if (v instanceof Blob) v = new Uint8Array(await v.arrayBuffer());
          if (v instanceof ArrayBuffer) v = new Uint8Array(v);
          if (ArrayBuffer.isView(v)) { const bytes = new Uint8Array(v.buffer, v.byteOffset, v.byteLength); const hits = find(bytes); report.push({ db: name, store, key: JSON.stringify(keys[index]).slice(0, 120), path, length: bytes.length, ops: hits }); return; }
          if (v && typeof v === "object") for (const [k, x] of Object.entries(v)) await walk(x, path + "." + k);
        };
        report.push(walk(value, ""));
      });
    }
    db.close();
  }
  await Promise.all(report.filter((r) => r instanceof Promise));
  return report.filter((r) => !(r instanceof Promise));
});
