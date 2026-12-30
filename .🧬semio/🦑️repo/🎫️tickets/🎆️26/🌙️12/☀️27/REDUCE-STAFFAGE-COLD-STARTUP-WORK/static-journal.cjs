/** 💾️ Checks concurrent edits and IndexedDB durability through the published application. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

(async () => {
  const [origin, engine = "chromium"] = process.argv.slice(2);
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    const context = await browser.newContext({ locale: "en-US" });
    const assets = [["walking-commuter", "Walking Commuter"], ["cyclist", "Cyclist"]];
    const tabs = await Promise.all(assets.map(() => context.newPage()));
    const errors = [];
    for (const page of tabs) page.on("pageerror", error => errors.push(error.message));
    await Promise.all(tabs.map((page, index) => page.goto(new URL("#/humans/" + assets[index][0], origin).href)));
    const favorites = (action) => tabs.map((page, index) => page.getByRole("button", { name: new RegExp(action + " " + assets[index][1] + " (?:to|from) favorites", "i") }));
    await Promise.all(favorites("Add").map(button => button.click()));
    const journal = () => tabs[0].evaluate(() => new Promise((resolve, reject) => {
      const request = indexedDB.open("semio.staffage.v1");
      request.onerror = () => reject(request.error);
      request.onsuccess = () => {
        const db = request.result;
        if (!db.objectStoreNames.contains("head") || !db.objectStoreNames.contains("events")) {
          db.close();
          return resolve(null);
        }
        const read = db.transaction(["head", "events"], "readonly");
        const head = read.objectStore("head").get("current");
        const events = read.objectStore("events").count();
        read.oncomplete = () => { db.close(); resolve({ revision: head.result?.revision ?? 0, events: events.result }); };
        read.onerror = () => { db.close(); reject(read.error); };
      };
    }));
    let checkpoint;
    for (let attempt = 0; attempt < 30; attempt++) {
      checkpoint = await journal();
      if (checkpoint?.events >= 2 && checkpoint.revision >= 2) break;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    assert(checkpoint?.events >= 2 && checkpoint.events <= 128 && checkpoint.revision >= 2);
    await Promise.all(tabs.map(page => page.reload()));
    await Promise.all(favorites("Remove").map(button => button.waitFor()));
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ engine, concurrentFavoritesPersisted: true, ...checkpoint }));
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
