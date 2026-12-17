import { expect, it, vi } from "vitest";
vi.mock("@semio-tech/framework/backbone", () => ({ encodeBackboneWorkerRequest: (value: unknown) => value, decodeBackboneWorkerResponse: (value: unknown) => value }));
import { workerCanvasOriginalPort } from "../🟦️.ts";

class WorkerFixture extends EventTarget {
  sent: any[] = [];
  postMessage(value: any) { this.sent.push(value.wire); }
  answer(request: any, status: string) { this.dispatchEvent(new MessageEvent("message", { data: { kind: "canvas-original-reply", documentId: request.documentId, clientInstanceId: request.clientInstanceId, operationId: request.operationId, status, ...(status === "opened" ? { length: 3, hash: "blake3:" + "a".repeat(64) } : {}) } })); }
  progress(request: any, verified: number, total: number) { this.dispatchEvent(new MessageEvent("message", { data: { kind: "canvas-original-reply", documentId: request.documentId, clientInstanceId: request.clientInstanceId, operationId: request.operationId, status: "progress", verified, total } })); }
}
const selector = { linkId: "image", hash: "blake3:" + "a".repeat(64) }, scope = { spaceId: "space", documentId: "doc", clientInstanceId: "client" };
const turn = async () => { await Promise.resolve(); await Promise.resolve(); };

it("keeps the next original queued until the Hub confirms the prior close", async () => {
  const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), abort = new AbortController();
  const first = port.open(selector, abort.signal); await turn(); worker.answer(worker.sent[0], "opened");
  const opened = await first; opened.cancel();
  const second = port.open(selector, abort.signal); await turn();
  expect(worker.sent.map(row => row.kind)).toEqual(["canvas-original-open", "canvas-original-cancel"]);
  worker.answer(worker.sent[0], "closed"); await turn();
  expect(worker.sent.at(-1).kind).toBe("canvas-original-open");
  worker.answer(worker.sent.at(-1), "opened"); const other = await second; other.cancel(); worker.answer(worker.sent.at(-2), "closed");
});

it("settles a retiring owner even when its document is no longer current", async () => {
  const worker = new WorkerFixture(); let current = true;
  const port = workerCanvasOriginalPort(worker as never, scope, () => current), abort = new AbortController();
  const first = port.open(selector, abort.signal); await turn(); worker.answer(worker.sent[0], "opened"); const opened = await first;
  opened.cancel(); const second = port.open(selector, abort.signal); current = false;
  worker.answer(worker.sent[0], "closed"); await expect(second).rejects.toThrow("stale-owner");
  expect(worker.sent.filter(row => row.kind === "canvas-original-open")).toHaveLength(1);
});

it("rejects an aborted page immediately but holds the next open until terminal", async () => {
  const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), abort = new AbortController();
  const first = port.open(selector, abort.signal); await turn(); worker.answer(worker.sent[0], "opened"); const opened = await first;
  const page = opened.read(0, 3, abort.signal), rejected = expect(page).rejects.toThrow("cancelled");
  abort.abort(); await rejected;
  const second = port.open(selector, new AbortController().signal); await turn();
  expect(worker.sent.map(row => row.kind)).toEqual(["canvas-original-open", "canvas-original-read", "canvas-original-cancel"]);
  worker.answer(worker.sent[0], "closed"); await turn();
  worker.answer(worker.sent.at(-1), "opened"); const other = await second; other.cancel(); worker.answer(worker.sent.at(-2), "closed");
});

it("fails the port closed if terminal acknowledgement never arrives", async () => {
  vi.useFakeTimers();
  try {
    const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), signal = new AbortController().signal;
    const first = port.open(selector, signal); await turn(); worker.answer(worker.sent[0], "opened"); const opened = await first;
    opened.cancel(); const second = port.open(selector, signal), rejected = expect(second).rejects.toThrow("stale-owner");
    await vi.advanceTimersByTimeAsync(30000); await rejected;
    expect(worker.sent.filter(row => row.kind === "canvas-original-open")).toHaveLength(1);
    await expect(port.open(selector, signal)).rejects.toThrow("stale-owner");
  } finally { vi.useRealTimers(); }
});

it("fails the pending owner and port when its Worker fails", async () => {
  const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), signal = new AbortController().signal;
  const first = port.open(selector, signal), rejected = expect(first).rejects.toThrow("unavailable");
  await turn(); worker.dispatchEvent(new Event("error")); await rejected;
  expect(port.isCurrent()).toBe(false);
  await expect(port.open(selector, signal)).rejects.toThrow("stale-owner");
  expect(worker.sent).toHaveLength(1);
});

it("times out an unanswered open and keeps its successor fenced through retirement", async () => {
  vi.useFakeTimers();
  try {
    const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), signal = new AbortController().signal;
    const first = port.open(selector, signal), rejected = expect(first).rejects.toThrow("timeout"); await turn();
    const second = port.open(selector, signal); await vi.advanceTimersByTimeAsync(30000); await rejected;
    expect(worker.sent.map(row => row.kind)).toEqual(["canvas-original-open", "canvas-original-cancel"]);
    worker.answer(worker.sent[0], "closed"); await turn();
    worker.answer(worker.sent.at(-1), "opened"); const other = await second; other.cancel(); worker.answer(worker.sent.at(-2), "closed");
  } finally { vi.useRealTimers(); }
});

it("times out an unanswered page without admitting a successor early", async () => {
  vi.useFakeTimers();
  try {
    const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), signal = new AbortController().signal;
    const first = port.open(selector, signal); await turn(); worker.answer(worker.sent[0], "opened"); const opened = await first;
    const page = opened.read(0, 3, signal), rejected = expect(page).rejects.toThrow("timeout");
    const second = port.open(selector, signal); await vi.advanceTimersByTimeAsync(30000); await rejected;
    expect(worker.sent.map(row => row.kind)).toEqual(["canvas-original-open", "canvas-original-read", "canvas-original-cancel"]);
    worker.answer(worker.sent[0], "closed"); await turn();
    worker.answer(worker.sent.at(-1), "opened"); const other = await second; other.cancel(); worker.answer(worker.sent.at(-2), "closed");
  } finally { vi.useRealTimers(); }
});

it("extends an opening deadline only for increasing progress with the same total", async () => {
  vi.useFakeTimers();
  try {
    const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), signal = new AbortController().signal;
    const first = port.open(selector, signal); await turn();
    await vi.advanceTimersByTimeAsync(20000); worker.progress(worker.sent[0], 1, 3);
    await vi.advanceTimersByTimeAsync(20000); worker.progress(worker.sent[0], 2, 3);
    await vi.advanceTimersByTimeAsync(20000); worker.answer(worker.sent[0], "opened");
    const opened = await first; opened.cancel(); worker.answer(worker.sent[0], "closed");
    expect(worker.sent.map(row => row.kind)).toEqual(["canvas-original-open", "canvas-original-cancel"]);
  } finally { vi.useRealTimers(); }
});

it("does not extend the deadline for duplicate, regressive, or inconsistent progress", async () => {
  vi.useFakeTimers();
  try {
    const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), signal = new AbortController().signal;
    const first = port.open(selector, signal), rejected = expect(first).rejects.toThrow("timeout"); await turn();
    await vi.advanceTimersByTimeAsync(10000); worker.progress(worker.sent[0], 2, 3);
    await vi.advanceTimersByTimeAsync(10000); worker.progress(worker.sent[0], 2, 3);
    await vi.advanceTimersByTimeAsync(10000); worker.progress(worker.sent[0], 1, 3); worker.progress(worker.sent[0], 3, 4);
    await vi.advanceTimersByTimeAsync(10000); await rejected;
    expect(worker.sent.map(row => row.kind)).toEqual(["canvas-original-open", "canvas-original-cancel"]);
    worker.answer(worker.sent[0], "closed");
  } finally { vi.useRealTimers(); }
});

it("does not extend an opening deadline from a foreign operation", async () => {
  vi.useFakeTimers();
  try {
    const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), signal = new AbortController().signal;
    const first = port.open(selector, signal), rejected = expect(first).rejects.toThrow("timeout"); await turn();
    await vi.advanceTimersByTimeAsync(20000); worker.progress({ ...worker.sent[0], operationId: "foreign" }, 1, 3);
    await vi.advanceTimersByTimeAsync(10000); await rejected; worker.answer(worker.sent[0], "closed");
  } finally { vi.useRealTimers(); }
});

it("does not extend a page deadline with old opening progress", async () => {
  vi.useFakeTimers();
  try {
    const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), signal = new AbortController().signal;
    const first = port.open(selector, signal); await turn(); worker.answer(worker.sent[0], "opened"); const opened = await first;
    const page = opened.read(0, 3, signal), rejected = expect(page).rejects.toThrow("timeout");
    await vi.advanceTimersByTimeAsync(20000); worker.progress(worker.sent[0], 1, 3);
    await vi.advanceTimersByTimeAsync(10000); await rejected; worker.answer(worker.sent[0], "closed");
  } finally { vi.useRealTimers(); }
});

it("does not extend the retirement deadline with late progress", async () => {
  vi.useFakeTimers();
  try {
    const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), signal = new AbortController().signal;
    const first = port.open(selector, signal); await turn(); worker.answer(worker.sent[0], "opened"); const opened = await first;
    opened.cancel(); const second = port.open(selector, signal), rejected = expect(second).rejects.toThrow("stale-owner");
    await vi.advanceTimersByTimeAsync(20000); worker.progress(worker.sent[0], 1, 3);
    await vi.advanceTimersByTimeAsync(10000); await rejected; expect(port.isCurrent()).toBe(false);
  } finally { vi.useRealTimers(); }
});

it("does not consume an opening reply for progress", async () => {
  const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), signal = new AbortController().signal;
  let settled = false; const first = port.open(selector, signal).then(value => { settled = true; return value; }); await turn();
  worker.progress(worker.sent[0], 1, 3); await turn(); expect(settled).toBe(false);
  worker.answer(worker.sent[0], "opened"); const opened = await first; expect(opened.length).toBe(3); opened.cancel();
});

it("retires an aborted queued open without disturbing the current owner", async () => {
  const worker = new WorkerFixture(), port = workerCanvasOriginalPort(worker as never, scope, () => true), signal = new AbortController().signal;
  const first = port.open(selector, signal); await turn(); worker.answer(worker.sent[0], "opened"); const opened = await first;
  const queued = new AbortController(), second = port.open(selector, queued.signal), rejected = expect(second).rejects.toThrow("cancelled"); queued.abort(); await rejected;
  expect(worker.sent.map(row => row.kind)).toEqual(["canvas-original-open"]); opened.cancel(); worker.answer(worker.sent[0], "closed");
  expect(port.isCurrent()).toBe(true);
});
