import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️.json";
import { OriginalReceiptQueue } from "../🟦️.ts";
import { FrameTurnScheduler } from "../../../../🧵️frame-turn-scheduler/🟦️.ts";

test("bounded receipt credit parks and wakes without losing order", async () => {
  const batches: number[][] = [];
  let release!: () => void;
  let wakes = 0;
  const queue = new OriginalReceiptQueue<number>(async (items) => { batches.push([...items]); await new Promise<void>(resolve => { release = resolve; }); });
  queue.setWake(() => wakes++);
  for (let i = 0; i < fixture.admitted; i++) queue.enqueue(i);
  expect(queue.pending).toBe(fixture.capacity);
  expect(queue.ready).toBe(false);
  expect(() => queue.enqueue(99)).toThrow("held");
  await Promise.resolve(); await Promise.resolve();
  expect(batches.map(batch => batch.length)).toEqual([fixture.batchLimit]);
  release();
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(wakes).toBe(1);
  expect(queue.ready).toBe(true);
  expect(batches.map(batch => batch.length)).toEqual(fixture.batches);
  release();
  await queue.drain();
  expect(queue.pending).toBe(0);
  expect(batches.flat()).toEqual(Array.from({ length: fixture.admitted }, (_, index) => index));
  const db = new Database(":memory:");
  try { expect(db.query("SELECT ? - ? AS free").get(fixture.capacity, fixture.admitted)).toEqual({ free: 0 }); } finally { db.close(); }
});

test("a failed batch retains its owners and accepted prefix", async () => {
  const failure = Object.assign(Error("refused"), { acceptedPrefix: fixture.acceptedPrefix });
  const queue = new OriginalReceiptQueue<number>(async () => { throw failure; });
  for (let i = 0; i < fixture.failureEpoch; i++) queue.enqueue(i);
  await expect(queue.drain()).rejects.toBe(failure);
  expect(queue.pending).toBe(fixture.failureEpoch);
  expect(queue.failure).toBe(failure);
});

test("the worker scheduler parks before sequence assignment and closes while full", async () => {
  const tasks: (() => void)[] = [];
  let release!: () => void;
  let sequence = 0;
  let closed = false;
  const queue = new OriginalReceiptQueue<number>(async () => { await new Promise<void>(resolve => { release = resolve; }); });
  const scheduler = new FrameTurnScheduler(task => tasks.push(task), () => { if (!queue.ready) return false; sequence++; return false; }, () => { closed = true; return true; }, () => { if (!queue.ready) return false; return false; });
  queue.setWake(() => scheduler.requestRuntimeWake());
  for (let i = 0; i < fixture.capacity; i++) queue.enqueue(i);
  scheduler.request(); tasks.shift()!();
  expect(sequence).toBe(0);
  expect(tasks).toHaveLength(0);
  await Promise.resolve(); await Promise.resolve();
  release(); await new Promise(resolve => setTimeout(resolve, 0));
  while (tasks.length) tasks.shift()!();
  expect(sequence).toBe(1);
  scheduler.beginClose(); tasks.shift()!();
  expect(closed).toBe(true);
  release(); await queue.drain();
});
