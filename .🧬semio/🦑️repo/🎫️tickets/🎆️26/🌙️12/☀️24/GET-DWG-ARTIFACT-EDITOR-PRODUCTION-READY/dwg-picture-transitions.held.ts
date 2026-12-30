
import { test, expect } from "bun:test";
import Decimal from "decimal.js";
import cases from "./dwg-picture-transitions.json";

const path = "\u270F\uFE0Fs/\u{1f50c}\uFE0Fplugins/\u{1f5c4}\uFE0Fstdio/\u{1f5ff}\uFE0Fartifacts/\u{1f58a}\uFE0Fdwg/\u{1f3c5}\uFE0Fstandards/\u{1f51f}ac1024/\u{1fa86}\uFE0Fsubsets/\u2733\uFE0Fany/\u{1f441}\uFE0Fviewer/\u{1f5bc}\uFE0Fcanvas/\u{1f5fa}\uFE0Fpicture/\u{1f980}\uFE0F.rs";

test("neutral transitions preserve patch and rebuilding decisions", () => {
  for (const c of cases) {
    const regroup = c.fresh || !c.styled || !c.known || !c.same;
    const original = !c.fresh && c.oldGroups.length === c.newGroups.length && c.oldGroups.every((v, i) => v === c.newGroups[i]) ? "patch" : "rebuild";
    const candidate = !c.fresh && (!regroup || (c.oldGroups.length === c.newGroups.length && c.oldGroups.every((v, i) => v === c.newGroups[i]))) ? "patch" : "rebuild";
    expect(original, c.name).toBe(c.decision);
    expect(candidate, c.name).toBe(original);
    if (!regroup) expect(c.oldGroups).toEqual(c.newGroups);
  }
});

test("independent decimal arithmetic agrees on wrapping group boundaries", () => {
  Decimal.set({ precision: 60 });
  const factor = new Decimal("11400714819323198485");
  const modulus = new Decimal(2).pow(64);
  const shift = new Decimal(2).pow(58);
  let count = 0;
  for (let i = 1; i <= 4096; i++) {
    const independent = new Decimal(i).mul(factor).mod(modulus).dividedToIntegerBy(shift).isZero();
    const native = (BigInt.asUintN(64, BigInt(i) * 0x9e3779b97f4a7c15n) >> 58n) === 0n;
    expect(native).toBe(independent);
    if (native) count++;
  }
  expect(count).toBe(63);
});

test("live source has held optimization and still patches bookkeeping", async () => {
  const source = await Bun.file(path).text();
  expect(source.includes("let regroup = fresh || !styled || build.is_none() || self.build != build;")).toBe(true);
  expect(source.includes("return self.manifest.patch(heads);")).toBe(true);
});
