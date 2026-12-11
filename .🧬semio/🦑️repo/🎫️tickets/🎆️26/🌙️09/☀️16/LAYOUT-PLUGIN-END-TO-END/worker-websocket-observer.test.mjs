/** 🧪 Observes a worker-owned WebSocket using the real Chromium browser protocol. */
import assert from "node:assert/strict";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(root).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const server = Bun.serve({ port: 0, fetch(request, server) { const url = new URL(request.url); if (url.pathname === "/socket") return server.upgrade(request) ? undefined : new Response("upgrade failed", { status: 400 }); if (url.pathname === "/worker.js") return new Response(`const socket = new WebSocket("ws://" + self.location.host + "/socket"); socket.binaryType = "arraybuffer"; socket.onopen = () => socket.send(new Uint8Array([1,2,3])); socket.onmessage = event => self.postMessage(Array.from(new Uint8Array(event.data)));`, { headers: { "content-type": "application/javascript" } }); return new Response("<!doctype html><title>worker socket fixture</title>", { headers: { "content-type": "text/html" } }); }, websocket: { message(socket, message) { socket.send(message); } } });
const browser = await chromium.launch({ channel: "chromium", headless: true });
try {
 const page = await browser.newPage(); const observed = [];
 page.on("websocket", socket => { socket.on("framesent", event => observed.push(["sent", [...event.payload]])); socket.on("framereceived", event => observed.push(["received", [...event.payload]])); });
 await page.goto(server.url.href);
 const reply = await page.evaluate(() => new Promise((resolve, reject) => { const worker = new Worker("/worker.js"); worker.onmessage = event => { worker.terminate(); resolve(event.data); }; worker.onerror = event => reject(event.message); setTimeout(() => reject(new Error("worker timeout")), 5000); }));
 assert.deepEqual(reply, [1,2,3]);
 await page.waitForTimeout(100);
 assert.deepEqual(observed, [["sent", [1,2,3]], ["received", [1,2,3]]]);
 console.log(JSON.stringify({ workerRoundTrip: reply, pageWebsocketEvents: observed }));
} finally { await browser.close(); server.stop(true); }
