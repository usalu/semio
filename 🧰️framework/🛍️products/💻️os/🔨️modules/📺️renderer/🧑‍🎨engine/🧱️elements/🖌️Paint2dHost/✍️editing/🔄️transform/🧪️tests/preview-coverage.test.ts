import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { applyLiftCoverageV1 } from "../🫙️preview-resources/🟦️.ts";
import fixture from "./preview-coverage.json";

const input = () => Uint8ClampedArray.from(fixture.alpha.flatMap(alpha => [10, 20, 30, alpha]));

test("lift coverage is bounded and agrees with the independent SQLite rounding oracle", async () => {
  const pixels = input(), coverage = Uint8Array.from(fixture.coverage), db = new Database(":memory:");
  const oracle = db.query("SELECT CAST(round(?1 * ?2 / 255.0) AS INTEGER) AS alpha");
  let turns = 0;
  expect(await applyLiftCoverageV1(pixels, coverage, new AbortController().signal, fixture.grant, async () => { turns++; })).toBe(true);
  expect(turns).toBe(Math.floor((coverage.length - 1) / fixture.grant));
  for (let at = 0; at < coverage.length; at++) {
    const expected = oracle.get(fixture.alpha[at], fixture.coverage[at]) as { alpha: number };
    expect(Array.from(pixels.slice(at * 4, at * 4 + 4))).toEqual([10, 20, 30, expected.alpha]);
  }
  db.close();
});

test("cancellation between turns stops before touching the next pixels", async () => {
  const pixels = input(), original = input(), controller = new AbortController();
  let turns = 0;
  expect(await applyLiftCoverageV1(pixels, Uint8Array.from(fixture.coverage), controller.signal, fixture.grant, async () => { turns++; controller.abort(); })).toBe(false);
  expect(turns).toBe(1);
  expect(Array.from(pixels.slice(fixture.grant * 4))).toEqual(Array.from(original.slice(fixture.grant * 4)));
});

test("pre-cancelled work touches no pixels and invalid grants are refused", async () => {
  const pixels = input(), before = input(), controller = new AbortController();
  controller.abort();
  expect(await applyLiftCoverageV1(pixels, Uint8Array.from(fixture.coverage), controller.signal)).toBe(false);
  expect(pixels).toEqual(before);
  await expect(applyLiftCoverageV1(pixels, Uint8Array.from(fixture.coverage), new AbortController().signal, 0)).rejects.toThrow();
  await expect(applyLiftCoverageV1(pixels, new Uint8Array(1), new AbortController().signal)).rejects.toThrow();
});
