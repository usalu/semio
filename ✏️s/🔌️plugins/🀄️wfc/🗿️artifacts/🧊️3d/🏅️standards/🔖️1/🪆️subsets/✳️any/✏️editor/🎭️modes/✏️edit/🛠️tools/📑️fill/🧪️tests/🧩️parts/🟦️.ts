// 🧩️ An independent reading of the parts format: splitting at the byte limit gives the committed parts, and only an unbroken run of them joins back to the whole.

import { describe, expect, it } from "bun:test";
import law from "../🧫️fixtures/🧩️parts.json";

type Tick = Record<string, unknown> & { run: number; revision: number; sourceRevision: number[]; part?: number; parts?: number };
type Entry = { field: string; key: unknown; value?: unknown; cost: number };

const bytes = (value: unknown) => new TextEncoder().encode(JSON.stringify(value)).length;
const lists = ["removed", "wave", "undone"] as const;

const entries = (tick: any): Entry[] => [
  ...Object.entries(tick.assignments).map(([key, value]) => ({ field: "assignments", key, value, cost: bytes(key) + bytes(value) + 2 })),
  ...Object.entries(tick.counts).map(([key, value]) => ({ field: "counts", key, value, cost: bytes(key) + 12 })),
  ...lists.flatMap((field) => tick[field].map((key: string) => ({ field, key, cost: bytes(key) + 1 }))),
  ...tick.trace.map((key: any) => ({ field: "trace", key, cost: bytes(key.slotId) + bytes(key.tileId) + 48 })),
];

const blank = (tick: any) => ({ ...tick, assignments: {}, counts: {}, removed: [], wave: [], undone: [], trace: [] });

const split = (tick: any, limit: number): any[] => {
  const groups: Entry[][] = [[]];
  let used = 0;
  for (const entry of entries(tick)) {
    if (used > 0 && used + entry.cost > limit) {
      groups.push([]);
      used = 0;
    }
    used += entry.cost;
    groups[groups.length - 1]!.push(entry);
  }
  if (groups.length === 1) return [tick];
  return groups.map((group, part) => {
    const out: any = { ...blank(tick), part, parts: groups.length };
    for (const { field, key, value } of group) {
      if (field === "assignments" || field === "counts") out[field][key as string] = value;
      else out[field].push(key);
    }
    return out;
  });
};

const join = (received: Tick[]): any[] => {
  let held: any = null;
  const whole: any[] = [];
  for (const part of received) {
    if ((part.parts ?? 0) <= 1) {
      held = null;
      whole.push(part);
      continue;
    }
    if (part.part === 0) {
      held = structuredClone(part);
      continue;
    }
    const follows = held && held.run === part.run && held.revision === part.revision && held.parts === part.parts && held.part + 1 === part.part && String(held.sourceRevision) === String(part.sourceRevision);
    if (!follows) {
      held = null;
      continue;
    }
    held.part = part.part;
    for (const field of ["assignments", "counts"]) Object.assign(held[field], (part as any)[field]);
    for (const field of [...lists, "trace"]) held[field].push(...(part as any)[field]);
    if (held.part + 1 === held.parts) {
      const { part: _, parts: __, ...done } = held;
      whole.push(done);
      held = null;
    }
  }
  return whole;
};

describe("wfc3d parts", () => {
  it("splits at the byte limit", () => {
    expect(split(law.whole, law.limit)).toEqual(law.parts);
    expect(law.parts.length).toBeGreaterThan(2);
  });

  it("joins only an unbroken run of parts", () => {
    const parts = law.parts as unknown as Tick[];
    expect(join(parts)).toEqual([law.whole]);
    expect(join(parts.slice(0, -1))).toEqual([]);
    expect(join([parts[0]!, ...parts.slice(2)])).toEqual([]);
    expect(join([...parts.slice(0, 2), ...parts])).toEqual([law.whole]);
  });
});
