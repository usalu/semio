/** ⏱️ The jco clock leaf rewrite lowers the WASI monotonic `now` without the per-call task machinery and refuses a trampoline whose shape it does not know. */
import { expect, test } from "bun:test";
import { rewriteJcoClockLeaf, rewriteJcoComponentFactory } from "../🟦️.ts";

const component = (wiring: string, call = "_trackHostOperation(() => now())"): string => `export function instantiate(getCoreModule, imports, instantiateCore, options) {
  function toUint64(val) { return BigInt.asUintN(64, BigInt(val)); }
  const _trampoline23 = function() {
    const started = task.enterSync();
    let ret;
    try {
      ret = _withGlobalCurrentTaskMeta({ componentIdx: task.componentIdx(), taskID: task.id(), fn: () => ${call} });
    } catch (err) { throw err; }
    return toUint64(ret);
  }
  _trampoline23.fnName = 'wasi:clocks/monotonic-clock@0.2.12#now';
  const _trampoline24 = function(arg0) { return 0; }
  _trampoline24.fnName = 'wasi:clocks/monotonic-clock@0.2.12#subscribe-duration';
  const imports0 = {
    'wasi:clocks/monotonic-clock@0.2.0': {
      ${wiring}
      'subscribe-duration': Object.assign(_guardTrap(0, trampoline24, false), { _jcoMaySuspend: false }),
    },
  };
const { now, subscribeDuration } = imports['wasi:clocks/monotonic-clock'];
}
`;
const wired = "now: Object.assign(_guardTrap(0, trampoline23, false), { _jcoMaySuspend: false }),";

test("the monotonic now import is lowered straight to the shim and keeps its flags and its siblings", () => {
  const rewritten = rewriteJcoClockLeaf(component(wired));
  expect(rewritten).toContain("now: Object.assign((() => toUint64(now())), { _jcoMaySuspend: false }),");
  expect(rewritten).toContain("'subscribe-duration': Object.assign(_guardTrap(0, trampoline24, false), { _jcoMaySuspend: false }),");
  expect(rewritten).not.toContain("_guardTrap(0, trampoline23");
  expect(rewriteJcoClockLeaf(rewritten)).toBe(rewritten);
});

test("a rewritten clock returns the shim's reading as the same unsigned 64-bit value", () => {
  const rewritten = rewriteJcoClockLeaf(component(wired));
  const lowered = /now: Object\.assign\((\(\(\) => toUint64\(now\(\)\)\)), /.exec(rewritten)?.[1];
  expect(lowered).toBeDefined();
  const clock = (reading: bigint): (() => bigint) => new Function("now", "toUint64", `return ${lowered}`)(() => reading, (value: bigint) => BigInt.asUintN(64, BigInt(value)));
  expect(clock(1_234_567n)()).toBe(1_234_567n);
  expect(clock((1n << 64n) + 5n)()).toBe(5n);
});

test("a component that does not import the clock is left untouched", () => {
  const source = "export function instantiate(getCoreModule, imports, instantiateCore, options) {\n}\n";
  expect(rewriteJcoClockLeaf(source)).toBe(source);
});

test("an unknown trampoline shape is refused instead of silently keeping the slow path", () => {
  expect(() => rewriteJcoClockLeaf(component(wired, "somethingElse()"))).toThrow("unexpected shape");
  expect(() => rewriteJcoClockLeaf(component(`${wired}\n      other: Object.assign(_guardTrap(0, trampoline23, false), {}),`))).toThrow("unexpected shape");
});

test("the factory rewrite applies the clock leaf rewrite", () => {
  const rewritten = rewriteJcoComponentFactory(component(wired));
  expect(rewritten).toContain("(() => toUint64(now()))");
});
