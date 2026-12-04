import { expect, test } from "bun:test";
import { EventEmitter } from "node:events";
import { observeChildTargets } from "./worker-cdp.ts";

test("worker network setup precedes resume and failure still resumes", async () => {
  const emitter = new EventEmitter();
  const methods: string[] = [];
  const parent = {
    on: (method: string, handler: (event: any) => void) => emitter.on(method, handler),
    async send(method: string, params?: any) {
      if (method === "Target.sendMessageToTarget") {
        const command = JSON.parse(params.message);
        methods.push(`${params.sessionId}:${command.method}`);
        queueMicrotask(() => emitter.emit("Target.receivedMessageFromTarget", { sessionId: params.sessionId, message: JSON.stringify(command.method === "Network.enable" && params.sessionId === "bad" ? { id: command.id, error: { message: "unsupported" } } : { id: command.id, result: {} }) }));
      }
      return {};
    },
  };
  const setups = new Set<Promise<void>>();
  const errors: string[] = [];
  const observer = await observeChildTargets(parent, async lane => { await lane.send("Network.enable"); }, setups, errors);
  emitter.emit("Target.attachedToTarget", { sessionId: "good", targetInfo: { type: "worker" } });
  emitter.emit("Target.attachedToTarget", { sessionId: "bad", targetInfo: { type: "worker" } });
  emitter.emit("Target.attachedToTarget", { sessionId: "other", targetInfo: { type: "iframe" } });
  await Promise.all([...setups]);
  expect(methods).toEqual(["good:Network.enable", "bad:Network.enable", "other:Runtime.runIfWaitingForDebugger", "good:Runtime.runIfWaitingForDebugger", "bad:Runtime.runIfWaitingForDebugger"]);
  expect(errors).toEqual(["worker setup: Error: unsupported"]);
  await observer.close();
});
