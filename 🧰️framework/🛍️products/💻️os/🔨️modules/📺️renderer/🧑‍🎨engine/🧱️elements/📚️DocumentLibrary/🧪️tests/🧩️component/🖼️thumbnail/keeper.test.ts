import { describe, expect, it } from "bun:test";
import { createThumbnailKeeperV1, THUMBNAIL_POLICY_V1, type ThumbnailPortsV1 } from "../../../🖼️thumbnail/🟦️.ts";
import fixtures from "../../🧫️fixtures/🖼️thumbnail/🔣️.json" with { type: "json" };

const { id, revision, supersedingRevision, expectedExports } = fixtures.duplicateSaves;
const picture = new TextEncoder().encode(fixtures.pictures[0]!.svg);
const settle = async () => { for (let i = 0; i < 12; i++) await Promise.resolve(); };

function setup() {
  let due: (() => void) | undefined;
  let resolve: ((value: Uint8Array) => void) | undefined;
  let schedules = 0;
  const exports: number[] = [];
  const kept: string[] = [];
  const ports: ThumbnailPortsV1 = {
    picture: async (_id, _signal, rev) => { exports.push(rev); return new Promise<Uint8Array>(done => { resolve = done; }); },
    paint: async () => new Uint8Array(8),
    keep: async doc => { kept.push(doc); },
    schedule: run => { schedules++; due = run; return () => { if (due === run) due = undefined; }; },
    report: error => { throw error; },
  };
  return {
    keeper: createThumbnailKeeperV1(ports), exports, kept,
    get schedules() { return schedules; },
    run: () => { const task = due; due = undefined; task?.(); return !!task; },
    finish: () => { resolve!(picture); },
  };
}

describe("thumbnail duplicate saves", () => {
  it("does not restart a pending schedule", () => {
    const test = setup();
    test.keeper.saved(id, revision);
    test.keeper.saved(id, revision);
    expect(test.schedules).toBe(1);
  });

  it("does not enqueue a live duplicate", async () => {
    const test = setup();
    test.keeper.saved(id, revision);
    expect(test.run()).toBe(true);
    test.keeper.saved(id, revision);
    test.finish();
    await settle();
    expect(test.run()).toBe(false);
    expect(test.exports).toEqual(Array(expectedExports).fill(revision));
    expect(test.kept).toEqual([id]);
  });

  it("allows the same revision again after its running job was aborted", async () => {
    const test = setup();
    test.keeper.saved(id, revision);
    test.run();
    test.keeper.saved(id, supersedingRevision);
    test.keeper.saved(id, revision);
    test.finish();
    await settle();
    expect(test.run()).toBe(true);
    test.finish();
    await settle();
    expect(test.exports).toEqual([revision, revision]);
    expect(test.kept).toEqual([id]);
  });
  it("replaces a pending revision with the newer revision", async () => {
    const test = setup();
    test.keeper.saved(id, revision);
    test.keeper.saved(id, supersedingRevision);
    expect(test.run()).toBe(true);
    test.finish();
    await settle();
    expect(test.exports).toEqual([supersedingRevision]);
    expect(test.kept).toEqual([id]);
  });

  it("preserves the retry limit across duplicate notices", async () => {
    let due: (() => void) | undefined, exports = 0, reports = 0;
    const keeper = createThumbnailKeeperV1({
      picture: async () => { exports++; throw new Error("unavailable"); },
      paint: async () => null,
      keep: async () => {},
      schedule: run => { due = run; return () => { if (due === run) due = undefined; }; },
      report: () => { reports++; },
    });
    keeper.saved(id, revision);
    while (due) {
      keeper.saved(id, revision);
      const run = due;
      due = undefined;
      run();
      await settle();
    }
    expect(exports).toBe(THUMBNAIL_POLICY_V1.attempts);
    expect(reports).toBe(1);
  });
});
