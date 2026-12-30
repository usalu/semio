/** 🦊️ Tests the installed Firefox through WebDriver BiDi. */
import assert from "node:assert/strict";
import { once } from "node:events";
import { setTimeout as delay } from "node:timers/promises";
const socket = new WebSocket("ws://127.0.0.1:18769/session");
await once(socket, "open");
let id = 0;
const pending = new Map();
const errors = [];
socket.addEventListener("message", ({ data }) => {
  const message = JSON.parse(data);
  if (message.method === "log.entryAdded" && message.params.level === "error") errors.push(message.params.text);
  const item = pending.get(message.id);
  if (!item) return;
  pending.delete(message.id);
  clearTimeout(item.timer);
  if (message.type === "error") item.reject(new Error(message.message));
  else item.resolve(message.result);
});
function request(method, params) {
  const serial = ++id;
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => { pending.delete(serial); reject(new Error(method + " timed out")); }, 25000);
    pending.set(serial, { resolve, reject, timer });
    socket.send(JSON.stringify({ id: serial, method, params }));
  });
}
async function evaluate(context, expression) {
  const result = await request("script.evaluate", { expression, target: { context }, awaitPromise: true });
  assert.equal(result.type, "success");
  return result.result.value;
}
try {
  const { capabilities } = await request("session.new", { capabilities: { alwaysMatch: {} } });
  await request("session.subscribe", { events: ["log.entryAdded"] });
  const routes = [["#/", "main"], ["#/all", "main"], ["#/vegetation/agave", "main"], ["#/playground/plan", "[data-stage=plan]"]];
  if (process.env.STAFFAGE_VERIFY_FIREFOX_MODEL === "true") routes.push(["#/humans/walking-commuter?vp=model", '[data-model-stage][data-state="ready"]']);
  for (const [width, height] of [[320,760],[768,1024],[1440,900]]) {
    const { context } = await request("browsingContext.create", { type: "tab" });
    await request("browsingContext.setViewport", { context, viewport: { width, height } });
    for (const [route, ready] of routes) {
      await request("browsingContext.navigate", { context, url: new URL(route, process.argv[2]).href, wait: "complete" });
      let measured;
      for (let attempt = 0; attempt < 30; attempt++) {
        const sample = JSON.parse(await evaluate(context, `JSON.stringify({ready: !!document.querySelector(${JSON.stringify(ready)}), viewport: innerWidth, scroll: document.documentElement.scrollWidth, backend: document.querySelector('[data-model-stage]')?.getAttribute('data-backend')})`));
        if (sample.ready) { measured = sample; break; }
        await delay(200);
      }
      assert(measured, route);
      assert.equal(measured.viewport, width);
      assert(measured.scroll <= width, `${route} overflows ${width}px`);
      console.log(JSON.stringify({ firefox: capabilities.browserVersion, route, width, backend: measured.backend, errorCount: errors.length }));
      assert.deepEqual(errors.splice(0), []);
    }
    await request("browsingContext.close", { context });
  }
  await request("session.end", {});
} finally {
  socket.close();
}
