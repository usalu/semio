import { test, expect } from "bun:test";
import { activateFolderGuest } from "./folder-guest-new-abi.ts";
const setup = () => { const closed: unknown[] = [], original = {}, owner = { returnClosed: async (...args: unknown[]) => { closed.push(args); }, succeed: async () => original, receive: async () => {}, hold: async () => {} }; return { owner, original, closed }; };
test("adoption is exactly once and only during activation", async () => {
  const { owner, original, closed } = setup(); let acquire: any;
  const guest = await activateFolderGuest(async (_a, _g, fn, _clock, loader) => { acquire = fn; expect(typeof loader).toBe("function"); expect(fn().admission).toBe(original); expect(() => fn()).toThrow(); return 42; }, owner, original, [], []);
  expect(guest).toBe(42); expect(() => acquire()).toThrow(); expect(closed).toEqual([]);
});
test("unadopted admission returns to its exact stock", async () => {
  for (const kind of ["refused", "missing"]) { const { owner, original, closed } = setup(); await expect(activateFolderGuest(async () => { if (kind === "refused") throw Error("refused"); return {}; }, owner, original, [], [])).rejects.toThrow(); expect(closed).toEqual([[original, true]]); }
});
test("failure after adoption does not fabricate source closure", async () => { const { owner, original, closed } = setup(); await expect(activateFolderGuest(async (_a, _g, acquire) => { acquire(); throw Error("after"); }, owner, original, [], [])).rejects.toThrow(); expect(closed).toEqual([]); });
