import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { test } from "bun:test";
import type { BrowserContext, Page } from "playwright";
import { collectStartupTransfer } from "./startup-transfer-browser.ts";

test("captures page and dedicated-worker delivery, filters other origins and records redirects separately", async () => {
  const commands: string[] = [];
  class Transport extends EventEmitter {
    async send(method: string, arguments_: { sessionId?: string; message?: string } = {}) {
      commands.push(method);
      if (method === "Target.sendMessageToTarget") {
        const { id, method: childMethod } = JSON.parse(arguments_.message!);
        commands.push(childMethod);
        this.emit("Target.receivedMessageFromTarget", { sessionId: arguments_.sessionId, message: JSON.stringify({ id, result: {} }) });
      }
    }
    async detach() { commands.push("detach"); }
  }
  const parent = new Transport();
  const context = { newCDPSession: async () => parent } as unknown as BrowserContext;
  const capture = await collectStartupTransfer(context, {} as Page, "http://127.0.0.1:1234/");
  function event(method: string, params: object, child = false) {
    if (child) parent.emit("Target.receivedMessageFromTarget", { sessionId: "worker", message: JSON.stringify({ method, params }) });
    else parent.emit(method, params);
  }
  const origin = "http://127.0.0.1:1234";
  event("Target.attachedToTarget", { sessionId: "worker", targetInfo: { type: "worker" } });
  await Promise.resolve();
  event("Network.requestWillBeSent", { requestId: "1", request: { method: "HEAD", url: origin + "/renderer.js?query" } });
  event("Network.requestWillBeSent", { requestId: "1", request: { method: "GET", url: origin + "/pdf.core.wasm.gz.bin?h=" + "a".repeat(32) } }, true);
  event("Network.requestWillBeSent", { requestId: "2", request: { method: "GET", url: origin + "/old" } });
  event("Network.requestWillBeSent", { requestId: "2", request: { url: "http://example.test/other" }, redirectResponse: { status: 302 } });
  event("Network.loadingFinished", { requestId: "2", encodedDataLength: 9000 });
  assert.equal(capture.mark().totals.pending, 2);
  event("Network.responseReceived", { requestId: "1", response: { status: 200 } }, true);
  event("Network.loadingFinished", { requestId: "1", encodedDataLength: 4000 }, true);
  event("Network.responseReceived", { requestId: "1", response: { status: 200 } });
  event("Network.loadingFinished", { requestId: "1", encodedDataLength: 900 });
  assert.deepEqual(capture.mark().largest, [["/pdf.core.wasm.gz.bin", 4000, 1], ["/renderer.js", 900, 1]]);
  assert.equal(capture.mark().totals.wireBytes, 4900);
  assert.equal(capture.mark().totals.redirected, 1);
  assert.equal(capture.mark().totals.workerWireBytes, 4000);
  assert.equal(capture.mark().workerLanes, 1);
  assert.deepEqual(capture.mark().routes.map(({ method, queryKind, path, target }) => [method, queryKind, path, target]), [
    ["HEAD", "other", "/renderer.js", "page"], ["GET", "component", "/pdf.core.wasm.gz.bin", "worker"], ["GET", "none", "/old", "page"],
  ]);
  event("Network.requestWillBeSent", { requestId: "3", request: { method: "GET", url: origin + "/pdf.core.wasm.gz.bin?h=" + "a".repeat(32) } });
  event("Network.requestWillBeSent", { requestId: "4", request: { method: "GET", url: origin + "/pdf.core.wasm.gz.bin?h=" + "b".repeat(32) } });
  assert.deepEqual(capture.mark().routes.map(({ requestGroup, wireBytes }) => [requestGroup, wireBytes]),
    [[null,900],[1,4000],[2,0],[1,0],[3,0]]);
  assert.equal(JSON.stringify(capture.mark()).includes("a".repeat(32)), false);
  assert.equal(JSON.stringify(capture.mark()).includes("b".repeat(32)), false);
  await capture.stop();
  assert.ok(commands.includes("Runtime.runIfWaitingForDebugger"));
  assert.equal(commands.at(-1), "detach");
});
