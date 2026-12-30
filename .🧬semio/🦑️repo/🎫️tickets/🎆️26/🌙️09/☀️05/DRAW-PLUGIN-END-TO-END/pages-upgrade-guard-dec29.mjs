import assert from "node:assert/strict";

/** 🛟 Opens a controlled tab with a real storage transaction and a deferred worker acknowledgement. */
export async function holdDrawUpdate(page, policy) {
  const scope = await page.evaluate(async () => (await navigator.serviceWorker.getRegistration())?.scope);
  assert.ok(scope, "The Draw page must be inside an active worker scope");
  const tab = await page.context().newPage();
  assert.equal((await tab.goto(new URL("__draw_test_update_gate", scope).href))?.status(), 200);
  assert.equal(await tab.title(), "Draw update test gate");
  await tab.waitForFunction(() => !!navigator.serviceWorker.controller);
  await tab.evaluate(() => {
    window.drawUpdateGate = { preparations: 0, writing: false, released: false };
    navigator.serviceWorker.addEventListener("message", event => {
      if (event.data?.type !== "semio.prepare") return;
      const port = event.ports[0];
      if (!port) throw new Error("Missing update acknowledgement port");
      const gate = window.drawUpdateGate;
      gate.preparations++;
      gate.reply = approved => {
        gate.reply = undefined;
        port.postMessage(approved);
      };
    });
    navigator.serviceWorker.startMessages();
  });
  await page.bringToFront();
  await page.evaluate(() => {
    window.drawUpdatePreparations = 0;
    window.addEventListener("semio:before-update", () => window.drawUpdatePreparations++);
  });
  return {
    async waitForPreparation(attempt) {
      await page.waitForFunction(attempt => window.drawUpdatePreparations === attempt, attempt);
      await tab.waitForFunction(attempt => window.drawUpdateGate.preparations === attempt, attempt);
    },
    async holdStorage() {
      await tab.evaluate(async ({ name, format }) => {
        const database = await new Promise((resolve, reject) => {
          const open = indexedDB.open(name, format);
          open.onupgradeneeded = () => open.transaction.abort();
          open.onsuccess = () => resolve(open.result);
          open.onerror = () => reject(open.error);
        });
        const transaction = database.transaction("meta", "readwrite");
        const gate = window.drawUpdateGate;
        transaction.oncomplete = transaction.onabort = () => {
          gate.writing = false;
          database.close();
        };
        const store = transaction.objectStore("meta");
        const deadline = performance.now() + 20000;
        await new Promise((resolve, reject) => {
          const hold = () => {
            const read = store.get(["format"]);
            read.onerror = () => reject(read.error);
            read.onsuccess = () => {
              if (read.result !== format) {
                reject(new Error("Draw document storage has no recorded format"));
                return;
              }
              if (!gate.writing) {
                gate.writing = true;
                resolve();
              }
              if (!gate.released && performance.now() < deadline) hold();
            };
          };
          hold();
        });
      }, policy);
    },
    async reply(approved) {
      await tab.evaluate(approved => window.drawUpdateGate.reply(approved), approved);
    },
    async waitForReloadPreparation(attempt) {
      await page.waitForFunction(attempt => window.drawUpdatePreparations === attempt, attempt);
    },
    async releaseStorage() {
      const wasHeld = await tab.evaluate(() => {
        const gate = window.drawUpdateGate;
        gate.released = true;
        return gate.writing;
      });
      assert.equal(wasHeld, true, "The IndexedDB write lock ended before the reload assertion");
    },
    async close() {
      await tab.close();
    },
  };
}
