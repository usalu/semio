import { expect, test } from "bun:test";
import { EventEmitter } from "node:events";
import type { BrowserContext } from "playwright";
import { measureCompletedResponses } from "./startup-transfer.ts";

test("response measurement reports incomplete sizes and bounds its queue", async () => {
  const context = new EventEmitter();
  const finish = measureCompletedResponses(context as unknown as BrowserContext);
  context.emit("requestfinished", { sizes: async () => ({ responseBodySize: 7 }) });
  context.emit("requestfinished", { sizes: async () => { throw Error("unavailable"); } });
  for (let i=0; i<4095; i++) context.emit("requestfinished", { sizes: async () => ({ responseBodySize: 1 }) });
  expect(await finish()).toEqual({ completedResponseBodyTransferBytes: 4101, completedResponses: 4096, unavailableResponseSizes: 1, droppedResponses: 1 });
  expect(context.listenerCount("requestfinished")).toBe(0);
});

test("detaches at readiness and bounds a stuck size request", async () => {
  const context = new EventEmitter();
  const finish = measureCompletedResponses(context as unknown as BrowserContext, request => request.url().startsWith("http://local/"), 20);
  context.emit("requestfinished", { url: () => "http://other/file", sizes: async () => ({ responseBodySize: 99 }) });
  context.emit("requestfinished", { url: () => "http://local/good", sizes: async () => ({ responseBodySize: 7 }) });
  context.emit("requestfinished", { url: () => "http://local/stuck", sizes: () => new Promise(() => {}) });
  const started = Date.now();
  const result = finish();
  expect(context.listenerCount("requestfinished")).toBe(0);
  context.emit("requestfinished", { url: () => "http://local/late", sizes: async () => ({ responseBodySize: 88 }) });
  expect(await result).toEqual({ completedResponseBodyTransferBytes: 7, completedResponses: 2, unavailableResponseSizes: 1, droppedResponses: 0 });
  expect(Date.now() - started).toBeLessThan(1000);
});
