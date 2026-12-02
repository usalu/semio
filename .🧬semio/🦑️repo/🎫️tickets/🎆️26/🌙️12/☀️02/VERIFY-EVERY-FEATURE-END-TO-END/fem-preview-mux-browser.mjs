import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const [dimension = "2d", port = "6121"] = process.argv.slice(2);
assert.ok(dimension === "2d" || dimension === "3d");
assert.ok(/^\d{4,5}$/u.test(port) && Number(port) < 65536);
const app = { ...APPS[dimension], url: "http://127.0.0.1:" + port + "/" };
const browser = await chromium.launch();
const output = fileURLToPath(new URL("./🗑️generated/fem-preview-mux-browser/" + dimension + "/", import.meta.url));
const ctx = new Ctx(app, browser, { out: output, shots: output });
const received = [];
const socketErrors = [];
try {
  await ctx.init();
  ctx.page.on("websocket", socket => {
    if (new URL(socket.url()).pathname !== "/semio-stream-mux") return;
    socket.on("framereceived", ({ payload }) => {
      try { received.push(JSON.parse(String(payload))); } catch {}
    });
    socket.on("socketerror", error => socketErrors.push(String(error)));
  });
  await ctx.boot(180000);
  const found = await ctx.until(() => received.some(frame => frame.data?.kind === "snapshot" && frame.data.plugins?.some(plugin => plugin.pluginId === "fem")), 15000, 200);
  const caption = await ctx.caption();
  console.log(JSON.stringify({ caption, received, socketErrors }));
  assert.ok(found >= 0, "the running editor received a plugin snapshot with FEM on its real WebSocket");
  assert.deepEqual(socketErrors, []);
} finally {
  await browser.close();
}
