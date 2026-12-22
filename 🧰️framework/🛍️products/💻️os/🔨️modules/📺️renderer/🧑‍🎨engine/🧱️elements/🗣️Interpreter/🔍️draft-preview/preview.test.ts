import { expect, test } from "bun:test";
import cases from "./cases.json";
import { DraftPreviewLane } from "./🟦️";

test("stale results are discarded and pending work is coalesced", async () => {
  const pending: ((value: string) => void)[] = [];
  const seen: string[] = [];
  const lane = new DraftPreviewLane<string>((request) => new Promise(resolve => { seen.push(request.draft); pending.push(resolve); }));
  const owner = {};
  const shown: string[] = [];
  lane.request({ owner, target: "A1", revision: "1", draft: "=1" }, value => shown.push(value));
  await Promise.resolve();
  lane.request({ owner, target: "A1", revision: "1", draft: "=2" }, value => shown.push(value));
  lane.request({ owner, target: "A1", revision: "2", draft: "=3" }, value => shown.push(value));
  expect(seen).toEqual(["=1"]);
  pending.shift()!("old");
  for (let i = 0; i < 6; i++) await Promise.resolve();
  expect(seen).toEqual(cases.started);
  pending.shift()!("new");
  for (let i = 0; i < 6; i++) await Promise.resolve();
  expect(shown).toEqual(cases.published);
});

test("cancellation rejects a late response", async () => {
  let finish!: (value: string) => void;
  const lane = new DraftPreviewLane<string>(() => new Promise(resolve => { finish = resolve; }));
  const shown: string[] = [];
  lane.request({ owner: {}, target: "A1", revision: "1", draft: "=1" }, value => shown.push(value));
  await Promise.resolve();
  lane.cancel(); finish("late");
  for (let i = 0; i < 6; i++) await Promise.resolve();
  expect(shown).toEqual([]);
});
