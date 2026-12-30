/** 🗄️ A kept note of one browser profile as a file: every record of `semio.backbone` (bytes as base64) and the page's marks. */
export const dump = (page) => page.evaluate(async () => {
  const database = await new Promise((resolve) => { const request = indexedDB.open("semio.backbone"); request.onsuccess = () => resolve(request.result); });
  const store = database.transaction("documents").objectStore("documents");
  const ask = (request) => new Promise((resolve) => (request.onsuccess = () => resolve(request.result)));
  const [keys, values] = await Promise.all([ask(store.getAllKeys()), ask(store.getAll())]);
  database.close();
  const text = (bytes) => { let joined = ""; for (let at = 0; at < bytes.length; at += 32768) joined += String.fromCharCode(...bytes.subarray(at, at + 32768)); return btoa(joined); };
  return { records: keys.map((key, index) => [key, { ...values[index], ...(values[index].archive ? { archive: text(values[index].archive) } : {}) }]), marks: Object.entries(localStorage) };
});
export const restore = (page, kept) => page.evaluate(async (kept) => {
  const database = await new Promise((resolve) => { const request = indexedDB.open("semio.backbone"); request.onsuccess = () => resolve(request.result); });
  const transaction = database.transaction("documents", "readwrite");
  const store = transaction.objectStore("documents");
  store.clear();
  for (const [key, record] of kept.records) store.put({ ...record, ...(record.archive ? { archive: Uint8Array.from(atob(record.archive), (character) => character.charCodeAt(0)) } : {}) }, key);
  await new Promise((resolve) => (transaction.oncomplete = resolve));
  database.close();
  localStorage.clear();
  for (const [key, value] of kept.marks) localStorage.setItem(key, value);
  const actor = JSON.parse(localStorage.getItem("semio.device.sessions") ?? "[]")[0];
  if (actor) sessionStorage.setItem("semio.device.session", actor);
}, kept);

