import { expect, test } from "bun:test";
import { observeThenConfirmV1, reusableInventoryRowV1 } from "../../🟦️.ts";

/** 🔭️ A fake exclusive custody that records when it is held. */
const custody = () => {
  const state = { held: false, entered: 0 };
  const exclusive = async <V>(body: () => Promise<V>): Promise<V> => { state.held = true; state.entered++; try { return await body(); } finally { state.held = false; } };
  return { state, exclusive };
};

test("the long walk runs without exclusive custody, so a concurrent reader is admitted while it is blocked", async () => {
  const { state, exclusive } = custody();
  let release!: () => void;
  const blocked = new Promise<void>(resolve => { release = resolve; });
  let heldDuringWalk: boolean | undefined;
  const run = observeThenConfirmV1(async () => { heldDuringWalk = state.held; await blocked; return ["walked"]; }, exclusive, async observed => observed, async rows => rows);
  await Promise.resolve();
  const reader = (async () => state.held)();
  expect(await reader).toBe(false);
  expect(state.entered).toBe(0);
  release();
  expect(await run).toEqual(["walked"]);
  expect(heldDuringWalk).toBe(false);
  expect(state.entered).toBe(1);
});

test("a namespace changed between the walk and the exclusive step is walked again there; unchanged ones keep their walk", async () => {
  const observed = [
    { directory: "/g/a", identity: { id: 1 }, stamp: "s1", bytes: 10 },
    { directory: "/g/b", identity: { id: 2 }, stamp: "s2", bytes: 20 },
    { directory: "/g/c", identity: { id: 3 }, stamp: "s3", bytes: 30 },
  ];
  const walks: string[] = [];
  const current = { "/g/a": "s1", "/g/b": "s2-changed", "/g/c": "s3" } as Record<string, string>;
  const confirm = async (rows: typeof observed, touched: string[]) => Object.entries(current).map(([directory, stamp], index) => {
    const kept = reusableInventoryRowV1(rows, directory, stamp, { id: index + 1 }, touched);
    if (kept) return kept;
    walks.push(directory);
    return { directory, identity: { id: index + 1 }, stamp, bytes: 99 };
  });
  const { exclusive } = custody();
  const rows = await observeThenConfirmV1(async () => observed, exclusive, rows => confirm(rows, ["/g/c"]), async rows => rows);
  expect(walks.sort()).toEqual(["/g/b", "/g/c"]);
  expect(rows.map(row => row.bytes)).toEqual([10, 99, 99]);
});

test("a row whose identity changed is never reused", () => {
  const row = { directory: "/g/a", identity: { id: 1 }, stamp: "s" };
  expect(reusableInventoryRowV1([row], "/g/a", "s", { id: 1 })).toBe(row);
  expect(reusableInventoryRowV1([row], "/g/a", "s", { id: 2 })).toBeUndefined();
  expect(reusableInventoryRowV1(undefined, "/g/a", "s", { id: 1 })).toBeUndefined();
});
