import { expect, test } from "bun:test";
import { Vector2 } from "three";
import { measuredOpeningV1 } from "./bim-typed-distance.ts";

test("opening jamb distances obey the neutral metre vectors", async () => {
  const vectors = await Bun.file(new URL("./site/typed-distance-vectors.json", import.meta.url)).json();
  for (const row of vectors.cases) {
    const model = { walls: { w: { axis: { Line: { start: { x: row.start[0], y: row.start[1] }, end: { x: row.end[0], y: row.end[1] } } } } }, door_types: { d: { width: row.width } }, openings: { o: { host: "w", kind: { Door: { door_type: "d" } }, offset: row.offset } } };
    if (row.ok) {
      const start = new Vector2(...row.start), end = new Vector2(...row.end), direction = end.clone().sub(start).normalize();
      const jamb = start.clone().addScaledVector(direction, row.offset + (row.far ? row.width / 2 : -row.width / 2));
      expect(jamb.distanceTo(row.far ? end : start)).toBeCloseTo(row.distance, 6);
      expect(() => measuredOpeningV1(model, "o", row.distance, row.far, vectors.tolerance)).not.toThrow();
    }
    else expect(() => measuredOpeningV1(model, "o", row.distance, row.far, vectors.tolerance)).toThrow();
  }
});


test("the browser scenario measures both new doors and the edited original", async () => {
  const { CHECKS } = await import("./bim-acceptance-gaps.ts");
  const check = CHECKS.find(row => row.id === "typed-distance")!;
  const model = { walls: { n: { axis: { Line: { start: { x: 10, y: 6 }, end: { x: 0, y: 6 } } } }, s: { axis: { Line: { start: { x: 0, y: 0 }, end: { x: 10, y: 0 } } } } }, door_types: { d: { width: .9 } }, openings: { original: { host: "s", kind: { Door: { door_type: "d" } }, offset: 2 } } };
  const door = (offset: number) => ({ host: "n", kind: { Door: { door_type: "d" } }, offset });
  const first = structuredClone(model); first.openings.a = door(.95);
  const second = structuredClone(first); second.openings.b = door(9.05);
  const edited = structuredClone(second); edited.openings.original.offset = 1.45;
  const wrongEnd = structuredClone(second); wrongEnd.openings.b.offset = .95;
  const wrongEdited = structuredClone(edited); wrongEdited.openings.original.offset = 2;
  const disturbed = structuredClone(edited); disturbed.openings.a.offset = 2;
  const reversed = structuredClone(first); reversed.walls.n.axis.Line = { start: { x: 0, y: 6 }, end: { x: 10, y: 6 } };
  for (const [snapshots, fails] of [[[model, first, second, edited], false], [[model, { ...first, openings: { ...first.openings, a: door(2) } }, second, edited], true], [[model, first, wrongEnd, edited], true], [[model, first, second, wrongEdited], true], [[model, first, second, disturbed], true], [[model, reversed, second, edited], true], [[model, { ...first, door_types: {} }, second, edited], true]] as const) {
    const queue = [...snapshots], keys: string[] = [], notes: string[] = [];
    const driver: any = { counts: async () => ({ opening: 1 + Math.min(2, 4 - queue.length) }), picture: async () => Buffer.from("x"), changes: async () => Buffer.from("y"), arm: async () => {}, hover: async () => {}, press: async (key: string) => keys.push(key), enter: async () => {}, at: (x: number,y: number) => [x,y], idle: async () => {}, click: async () => {}, settle: async () => {}, expect: (ok: boolean, text: string) => { if (!ok) notes.push(text); }, action: async () => {}, download: async () => Buffer.from(JSON.stringify(queue.shift())) };
    if (fails) await expect(check.run(driver, { largeBytes: 1, waits: 1 })).rejects.toThrow();
    else { await check.run(driver, { largeBytes: 1, waits: 1 }); expect(queue).toHaveLength(0); expect(keys.filter(key => key === "Tab")).toHaveLength(2); expect(notes).toEqual([]); }
  }
});
