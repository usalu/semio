/** 🔮️ Independent oracle of the checkpoint binding fixture: two problems match when their canonical contents are equal; the digest is folded in BigInt arithmetic. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🪪️binding/🔣️.json";

type Problem = { weights: number[]; allowed: number[][]; nodes: number; edges: number[][]; pins: number[][]; domains: (number[] | null)[] | null; restart: number | null; attempts: number; seed?: number };
type Case = { id: string; inputs: Partial<Problem>; outcome: string };

//#region 🔮️Oracle
const problem = { ...(fixture.problem as unknown as Problem), seed: fixture.seed };
const canonical = (of: Problem) => ({
  input: JSON.stringify([of.seed, of.weights, [...of.allowed].map(pair => String([...pair].sort())).sort(), of.nodes, of.edges, of.restart, of.attempts]),
  pins: JSON.stringify(of.pins.map(String).sort()),
  restrictions: JSON.stringify(Array.from({ length: of.nodes }, (_, node) => of.domains?.[node] ?? [...of.weights.keys()])),
});

function verdict(entry: Case): string {
  const [own, other] = [canonical(problem), canonical({ ...problem, ...entry.inputs })];
  return (["input", "pins", "restrictions"] as const).find(part => own[part] !== other[part]) ?? "resumed";
}

function digest(bytes: number[]): bigint {
  const wrap = (value: bigint) => BigInt.asUintN(64, value);
  let state = 0xcbf29ce484222325n;
  for (let offset = 0; offset < bytes.length; offset += 4) {
    let z = wrap((state ^ BigInt(new DataView(Uint8Array.from(bytes.slice(offset, offset + 4)).buffer).getUint32(0, true))) + 0x9e3779b97f4a7c15n);
    z = wrap((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n);
    z = wrap((z ^ (z >> 27n)) * 0x94d049bb133111ebn);
    state = z ^ (z >> 31n);
  }
  return state;
}
//#endregion 🔮️Oracle

//#region 🧪️Cases
describe("wfc engine checkpoint binding fixture", () => {
  for (const entry of fixture.cases as Case[]) {
    test(entry.id, () => {
      expect(verdict(entry)).toBe(entry.outcome);
    });
  }
  test("integrity digest", () => {
    expect(String(digest(fixture.digest.vector))).toBe(fixture.digest.value);
  });
});
//#endregion 🧪️Cases
