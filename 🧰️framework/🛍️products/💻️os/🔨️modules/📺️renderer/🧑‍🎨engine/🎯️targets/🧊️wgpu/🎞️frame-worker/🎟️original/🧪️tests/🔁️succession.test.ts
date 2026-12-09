import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { FrameTurnScheduler } from "../../../🧵️frame-turn-scheduler/🟦️.ts";
import fixture from "./🔁️succession.json";
import { OriginalBrowserFrameSource, type OriginalBrowserFrameNative } from "../🟦️.ts";
import { KernelOriginalBootstrapStock, OriginalBootstrapOwner, RootOriginalBootstrapOwner } from "../../../../../../../../../../🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🟦️.ts";
import type { OriginalOperationAdmission, OriginalOperationReceipt } from "../../../../../../../../../../🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts";

test.each([false, true])("frame succession settles the predecessor, blocked first: %s", async (blocked) => {
  const grant = { maximumItems: 100, maximumCopyBytes: fixture.initialCopy, maximumCapacityBytes: 1000, maximumReleaseBytes: 1000, maximumDepth: 8 };
  const resources = { grant, fuel: 100, maximumElapsedUs: 10000n };
  const pool = new KernelOriginalBootstrapStock({ version: 1, operation: resources, stock: { ...resources, grant: { ...grant, maximumItems: 200, maximumCopyBytes: 2000, maximumCapacityBytes: 2000, maximumReleaseBytes: 2000 }, fuel: 200 } });
  const admission = pool.admit();
  const successor = { ...admission, operation: BigInt(fixture.successor) };
  const received: OriginalOperationReceipt[] = [];
  let wake!: () => void;
  let raw: bigint[] = [];
  let refusal = 0, attempts = 0, reservations = 0;
  const record = (args: readonly unknown[], copiedBytes = 0, items = 0, work = 0) => { raw = [args[0] as bigint, args[1] as bigint, args[2] as bigint, args[0] as bigint, args[9] as bigint, args[8] as bigint, ...args.slice(3, 8).map(value => BigInt(value as number)), BigInt(items), BigInt(copiedBytes), 0n, 0n, BigInt(work)]; };
  const native: OriginalBrowserFrameNative = {
    admitOriginalFrame(...args) { record(args); return true; },
    originalFrameReceiptScalar(index) { return raw[index]!; }, originalFrameReceiptRefusal() { return refusal; },
    assetDecodeStep(...args) { record(args, fixture.spentCopy); return 1; },
    succeedOriginalFrame(...args) { expect(args[4]).toBe(fixture.remainingCopy); expect(args[10]).toBe(successor.operation); attempts++; if (blocked && attempts === 1) { refusal = 1; record(args); return 2; } refusal = 0; expect(args[2]).toBe(BigInt(fixture.successorEpoch) + (blocked ? 2n : 0n)); record(args, 80, 1, 1); return 1; },
    tick(_timestamp, _sequence, _presentation, ...args) { refusal = 0; record(args); return 0; }, originalFrameOutputLength() { return 0; }, originalFrameOutputByte() { return 0; }, acknowledgeOriginalFrameOutput() { return true; },
    closeOriginalFrame(...args) { record(args); return true; }, closeOriginalFrameContext(...args) { record(args); return true; },
  };
  class Owner extends RootOriginalBootstrapOwner {
    async succeed(original: OriginalOperationAdmission) { reservations++; expect(received).toHaveLength(2); return super.succeed(original); }
    async receive(original: OriginalOperationAdmission, receipt: OriginalOperationReceipt) { await super.receive(original, receipt); received.push(receipt); }
  }
  const source = new OriginalBrowserFrameSource(native, new Owner(pool), admission, () => 100n, new WebAssembly.Memory({initial:1}));
  await source.admit(); source.assetDecode();
  expect(source.source.retainedRemaining.maximumCopyBytes).toBe(fixture.remainingCopy);
  const resumed = new Promise<void>(resolve => { wake = resolve; }); source.setReceiptWake(() => wake());
  expect(source.receiptReady("frame")).toBe(false); await resumed;
  if (blocked) { expect(source.receiptReady("frame")).toBe(true); expect(source.tick(1, 1n, 1n)).toBeUndefined(); const retry = new Promise<void>(resolve => { wake = resolve; }); expect(source.receiptReady("frame")).toBe(false); await retry; }
  expect(reservations).toBe(1);
  expect(source.receiptReady("frame")).toBe(true); expect(received.at(-1)?.successor).toBe(successor.operation);
  expect(source.source.tenure).toBe(successor.operation); expect(source.source.retainedRemaining.maximumCopyBytes).toBe(fixture.successorCopy);
  const db = new Database(":memory:"); try { expect(db.query("SELECT ? - ? AS remaining").get(fixture.initialCopy, fixture.spentCopy)).toEqual({ remaining: fixture.remainingCopy }); } finally { db.close(); }
  await source.close();
});

test("denied succession reaches the typed floor and cleanup remains possible", async () => {
  const admission: OriginalOperationAdmission = { operation: 1n, generation: 1n, grant: { maximumItems: 100, maximumCopyBytes: 1000, maximumCapacityBytes: 1000, maximumReleaseBytes: 1000, maximumDepth: 8 }, fuel: 100, maximumElapsedUs: 10000n };
  let raw: bigint[] = [], wake!: () => void, returned = false;
  const record = (args: readonly unknown[], bytes = 0) => { raw = [args[0] as bigint, args[1] as bigint, args[2] as bigint, args[0] as bigint, args[9] as bigint, args[8] as bigint, ...args.slice(3, 8).map(value => BigInt(value as number)), 0n, BigInt(bytes), 0n, 0n, 0n]; };
  const native: OriginalBrowserFrameNative = { admitOriginalFrame(...args) { record(args); return true; }, originalFrameReceiptScalar(index) { return raw[index]!; }, originalFrameReceiptRefusal() { return 0; }, assetDecodeStep(...args) { record(args, 960); return 1; }, succeedOriginalFrame() { throw Error("unexpected successor"); }, tick() { throw Error("floor must stop work"); }, originalFrameOutputLength() { return 0; }, originalFrameOutputByte() { return 0; }, acknowledgeOriginalFrameOutput() { return true; }, closeOriginalFrame(...args) { record(args); return true; }, closeOriginalFrameContext(...args) { record(args); return true; } };
  class Owner extends OriginalBootstrapOwner { async admit() { return admission; } async succeed(): Promise<OriginalOperationAdmission> { throw Error("pool empty"); } async receive() {} async hold() {} async returnClosed() { returned = true; } }
  const source = new OriginalBrowserFrameSource(native, new Owner(), admission, () => 100n, new WebAssembly.Memory({initial:1})); await source.admit(); source.assetDecode();
  const resumed = new Promise<void>(resolve => { wake = resolve; }); source.setReceiptWake(() => wake()); expect(source.receiptReady("frame")).toBe(false); await resumed;
  expect(source.receiptReady("frame")).toBe(true); expect(() => source.tick(1, 1n, 1n)).toThrow("original-stock-exhausted"); await source.close(); expect(returned).toBe(true);
});

test("close waits for the pending successor response without installing it", async () => {
  const admission: OriginalOperationAdmission = { operation: 1n, generation: 1n, grant: { maximumItems: 100, maximumCopyBytes: 1000, maximumCapacityBytes: 1000, maximumReleaseBytes: 1000, maximumDepth: 8 }, fuel: 100, maximumElapsedUs: 10000n };
  let raw: bigint[] = [], offer!: (value: OriginalOperationAdmission) => void, requested!: () => void, returned = false;
  const record = (args: readonly unknown[], bytes = 0) => { raw = [args[0] as bigint, args[1] as bigint, args[2] as bigint, args[0] as bigint, args[9] as bigint, args[8] as bigint, ...args.slice(3, 8).map(value => BigInt(value as number)), 0n, BigInt(bytes), 0n, 0n, 0n]; };
  const native: OriginalBrowserFrameNative = { admitOriginalFrame(...args) { record(args); return true; }, originalFrameReceiptScalar(index) { return raw[index]!; }, originalFrameReceiptRefusal() { return 0; }, assetDecodeStep(...args) { record(args, 800); return 1; }, succeedOriginalFrame() { throw Error("closed source installed successor"); }, tick() { return 0; }, originalFrameOutputLength() { return 0; }, originalFrameOutputByte() { return 0; }, acknowledgeOriginalFrameOutput() { return true; }, closeOriginalFrame(...args) { record(args); return true; }, closeOriginalFrameContext(...args) { record(args); return true; } };
  const reservation = new Promise<void>(resolve => { requested = resolve; });
  class Owner extends OriginalBootstrapOwner { async admit() { return admission; } async succeed() { requested(); return new Promise<OriginalOperationAdmission>(resolve => { offer = resolve; }); } async receive() {} async hold() {} async returnClosed() { returned = true; } }
  const source = new OriginalBrowserFrameSource(native, new Owner(), admission, () => 100n, new WebAssembly.Memory({initial:1})); await source.admit(); source.assetDecode(); expect(source.receiptReady("frame")).toBe(false); await reservation;
  const closing = source.close(); expect(returned).toBe(false); offer({ ...admission, operation: 2n }); await closing; expect(returned).toBe(true); expect(source.source.tenure).toBe(1n);
});


test("blocked frame succession retains its frame turn across an idle decoder wake", async () => {
  const admission: OriginalOperationAdmission = { operation: 1n, generation: 1n, grant: { maximumItems: 100, maximumCopyBytes: 1000, maximumCapacityBytes: 1000, maximumReleaseBytes: 1000, maximumDepth: 8 }, fuel: 100, maximumElapsedUs: 10000n };
  let raw: bigint[] = [], frameTurns = 0, attempts = 0, decoderTurns = 0;
  const record = (args: readonly unknown[], bytes = 0) => { raw = [args[0] as bigint, args[1] as bigint, args[2] as bigint, args[0] as bigint, args[9] as bigint, args[8] as bigint, ...args.slice(3, 8).map(value => BigInt(value as number)), 0n, BigInt(bytes), 0n, 0n, 0n]; };
  const native: OriginalBrowserFrameNative = { admitOriginalFrame(...args) { record(args); return true; }, originalFrameReceiptScalar(index) { return raw[index]!; }, originalFrameReceiptRefusal() { return 0; }, assetDecodeStep(...args) { record(args, decoderTurns++ === 0 ? 800 : 0); return 1; }, succeedOriginalFrame(...args) { attempts++; record(args); return 2; }, tick(_t, _s, _p, ...args) { frameTurns++; record(args); return 0; }, originalFrameOutputLength() { return 0; }, originalFrameOutputByte() { return 0; }, acknowledgeOriginalFrameOutput() { return true; }, closeOriginalFrame(...args) { record(args); return true; }, closeOriginalFrameContext(...args) { record(args); return true; } };
  class Owner extends OriginalBootstrapOwner { async admit() { return admission; } async succeed() { return { ...admission, operation: 2n }; } async receive() {} async hold() {} async returnClosed() {} }
  const source = new OriginalBrowserFrameSource(native, new Owner(), admission, () => 100n, new WebAssembly.Memory({initial:1}));
  await source.admit(); source.assetDecode();
  const tasks: (() => void)[] = [];
  const scheduler = new FrameTurnScheduler(task => tasks.push(task), () => { if (!source.receiptReady("frame")) return false; source.tick(1, 1n, 1n); return false; }, () => true, () => { if (!source.receiptReady("assetDecode")) return false; source.assetDecode(); return false; });
  source.setReceiptWake(() => scheduler.requestRuntimeWake()); scheduler.request(); tasks.shift()!();
  for (let turn = 0; turn < 20 && frameTurns === 0; turn++) { await new Promise(resolve => setTimeout(resolve, 0)); while (tasks.length) tasks.shift()!(); }
  expect(attempts).toBeGreaterThan(0); expect(frameTurns).toBe(1);
});
