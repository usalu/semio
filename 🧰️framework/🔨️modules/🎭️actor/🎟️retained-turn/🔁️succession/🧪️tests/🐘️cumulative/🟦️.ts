/** 🐘️ Laws of long sessions under the stock the renderer actually ships: cumulative traffic never ends a session, a runaway still stops. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { KernelOriginalBootstrapStock, originalBootstrapStockFromWire } from "../../../🏛️bootstrap/🟦️.ts";
import { OriginalOperationSource, OriginalStockExhausted } from "../../../🟦️.ts";
import shipped from "../../../../../🖼️canvas/🧵️renderer-work/🔣️stock.json";

const PAGE = 64 * 1024 * 1024;
const TURNS = 160;

function session(renewed: boolean) {
  const stock = new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(shipped)), admission = stock.admit();
  let now = 0n, successions = 0, moved = 0;
  const source = new OriginalOperationSource(admission, () => now++);
  const turn = () => {
    source.requireStock();
    const issued = source.issue(), successor = renewed && source.lowWater ? stock.succeed(admission) : undefined;
    const receipt = { input: issued.input, spent: { copiedItems: 1, copiedBytes: PAGE, retainedCapacityBytes: 0, releasedBytes: PAGE }, workUnitsSpent: 1, ...(successor ? { successor: successor.operation } : {}) };
    if (successor) { source.succeed(receipt, successor); successions += 1; } else source.receive(receipt);
    stock.receive(admission, receipt);
    moved += PAGE;
  };
  return { source, turn, get successions() { return successions; }, get moved() { return moved; } };
}

test("more than 8 GiB of cumulative copies and releases leave the session alive through renewal", () => {
  const host = session(true);
  for (let index = 0; index < TURNS; index += 1) host.turn();
  const database = new Database(":memory:");
  expect((database.query("select ?1 * ?2 > 8 * 1024 * 1024 * 1024 as past").get(TURNS, PAGE) as { past: number }).past).toBe(1);
  database.close();
  expect(host.moved).toBe(TURNS * PAGE);
  expect(host.successions).toBeGreaterThanOrEqual(4);
  expect(() => host.source.requireStock()).not.toThrow();
});

test("a session nobody renews stops typed at the floor before its stock is gone", () => {
  const host = session(false);
  let refusal: unknown;
  try { for (let index = 0; index < TURNS; index += 1) host.turn(); } catch (failure) { refusal = failure; }
  expect(refusal).toBeInstanceOf(OriginalStockExhausted);
  expect(host.moved).toBeLessThan(shipped.operation.grant.maximumCopyBytes);
});

test("twenty jobs of 700 MB each in a row survive, the stock renewed only between jobs", () => {
  const stock = new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(shipped)), admission = stock.admit();
  let now = 0n;
  const source = new OriginalOperationSource(admission, () => now++);
  for (let job = 0; job < 20; job += 1) {
    const successor = source.lowWater ? stock.succeed(admission) : undefined;
    for (let index = successor ? -1 : 0; index < 700 * 1024 * 1024 / PAGE; index += 1) {
      source.requireStock();
      const issued = source.issue(), bytes = index < 0 ? 0 : PAGE, next = index < 0 ? successor : undefined;
      const receipt = { input: issued.input, spent: { copiedItems: 1, copiedBytes: bytes, retainedCapacityBytes: bytes, releasedBytes: bytes }, workUnitsSpent: 1, ...(next ? { successor: next.operation } : {}) };
      if (next) source.succeed(receipt, next); else source.receive(receipt);
      stock.receive(admission, receipt);
    }
  }
  expect(() => source.requireStock()).not.toThrow();
});
