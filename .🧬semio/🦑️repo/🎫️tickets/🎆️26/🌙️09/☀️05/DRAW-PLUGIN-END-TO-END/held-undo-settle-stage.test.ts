import { expect, test } from "bun:test";
import { settlePluginTurn } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔁️turn-settle/🟦️.ts";

const effect = { tag: "blob-load", val: { req: 1n, params: { hash: "a".repeat(64) } } };
const initial = () => ({ status: "idle", effects: [effect], uiPatches: [], nextWake: null, deferredEvents: 0, commandIngress: { tag: "idle" } });
const accept = async () => ({ acknowledgements: [], turns: [] });

test("drain parks exactly one eligible read without changing guest status", async () => {
  const turn = initial();
  let starts = 0;
  const park = { parked: false, prepare: (value: unknown) => { expect(value).toBe(effect); return () => { starts++; return true; }; } };
  const result = await (settlePluginTurn as any)("parked-settle-proof", turn, "UserVisible", new Set(), accept, false, undefined, undefined, undefined, undefined, undefined, park);
  expect(starts).toBe(1);
  expect(park.parked).toBe(true);
  expect(result.effects).toEqual([]);
  expect(result.status).toBe(turn.status);
  expect(result.commandIngress).toEqual(turn.commandIngress);
});

test("receipt and command ownership keep reads on the inline path", async () => {
  for (const change of [{ lifecycleReceipt: new Uint8Array([1]) }, { uiPatchReceipt: new Uint8Array([1]) }, { commandIngress: { tag: "command-pending" } }]) {
    const turn = { ...initial(), ...change };
    let prepares = 0;
    const park = { parked: false, prepare: () => { prepares++; return () => true; } };
    const result = await (settlePluginTurn as any)("unparked-settle-proof", turn, "UserVisible", new Set(), accept, false, undefined, undefined, undefined, undefined, undefined, park);
    expect(prepares).toBe(0);
    expect(park.parked).toBe(false);
    expect(result.effects).toEqual([effect]);
  }
});

test("mixed effects remain inline and sink rejection keeps the page", async () => {
  for (const effects of [[effect, { tag: "other" }], [effect]]) {
    const turn = { ...initial(), effects };
    let prepares = 0;
    const park = { parked: false, prepare: () => { prepares++; return undefined; } };
    const result = await (settlePluginTurn as any)("unparked-effects-proof", turn, "UserVisible", new Set(), accept, false, undefined, undefined, undefined, undefined, undefined, park);
    expect(prepares).toBe(effects.length === 1 ? 1 : 0);
    expect(park.parked).toBe(false);
    expect(result.effects).toEqual(effects);
  }
});
