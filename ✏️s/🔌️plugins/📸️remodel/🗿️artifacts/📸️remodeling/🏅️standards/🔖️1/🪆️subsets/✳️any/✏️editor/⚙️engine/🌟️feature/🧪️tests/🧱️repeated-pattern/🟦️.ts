/** 🧱️ The repeated-pattern fixture against mathjs: what a blind ratio test finds and what each geometry adds to it. */
import { expect, test } from "bun:test";
import { bitAnd, bitXor, multiply } from "mathjs";
import fixture from "../🧫️fixtures/🧱️repeated-pattern.json";

const bits = (a: string[], b: string[]) =>
  a.reduce((sum, word, i) => {
    let difference = bitXor(BigInt(`0x${word}`), BigInt(`0x${b[i]}`)) as unknown as bigint;
    for (; difference > 0n; difference = bitAnd(difference, difference - 1n) as unknown as bigint) sum++;
    return sum;
  }, 0);
const all = fixture.pointsA.map((_, i) => i);
const nearest = (descriptor: string[], pool: number[], others: string[][]) => {
  const ranked = pool.map((j) => [bits(descriptor, others[j]), j]).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  return { distance: ranked[0][0], index: ranked[0][1], second: ranked[1]?.[0] ?? Infinity };
};
const blind = all.filter((i) => {
  const forward = nearest(fixture.descriptorsA[i], all, fixture.descriptorsB);
  return forward.distance < fixture.ratio * forward.second && nearest(fixture.descriptorsB[forward.index], all, fixture.descriptorsA).index === i;
});

function guided(offset: (line: number[], point: number[]) => number, matrix: number[][]) {
  const claims = new Map<number, [number, number]>();
  for (const i of all.filter((i) => !blind.includes(i))) {
    const line = multiply(matrix, [...fixture.pointsA[i], 1]) as number[];
    const pool = all.filter((j) => !blind.includes(j) && offset(line, fixture.pointsB[j]) <= fixture.bandPx);
    if (!pool.length) continue;
    const found = nearest(fixture.descriptorsA[i], pool, fixture.descriptorsB);
    if (found.distance > 64 || (found.second !== Infinity && found.distance >= 0.9 * found.second)) continue;
    const claim = claims.get(found.index);
    if (!claim || found.distance < claim[0]) claims.set(found.index, [found.distance, i]);
  }
  return [...claims].sort((a, b) => a[0] - b[0]).map(([j, [, i]]) => [i, j]);
}

test("a blind ratio test drops every corner of the repeated windows", () => {
  expect(blind.length).toBe(fixture.expectedBlind);
});

test("the verified geometry recovers them", () => {
  expect(guided(([x, y, w], point) => Math.hypot(x / w - point[0], y / w - point[1]), fixture.homography)).toEqual(fixture.expectedHomography);
  expect(guided(([x, y, w], point) => Math.abs(x * point[0] + y * point[1] + w) / Math.hypot(x, y), fixture.fundamental)).toEqual(fixture.expectedEpipolar);
});
