/** 👥️ Independent oracle for the shared presence fixture: validates every reachable presence against the generated schema, recomputes sparse members and the final per-peer states with plain last-writer-wins arithmetic, and checks that coalesced and partitioned delivery equal sequential delivery. */
import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { assign, cloneDeep, isEqual, pickBy } from "lodash";
import { parseProcess3dPresence } from "../../🧬️schema/🟦️.ts";

type Presence = { engagementInput: string; cameraPosition: number[]; cameraTarget: number[]; cameraFov: number };
type Edit = { kind: "engagement"; value: string } | { kind: "camera"; position: number[]; target: number[]; fov: number };
type Diff = Partial<Presence>;

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/presence-peers.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json", import.meta.url), "utf8"));

const diffOf = (base: Presence, edit: Edit): Diff => {
  const next: Diff = edit.kind === "engagement" ? { engagementInput: edit.value } : { cameraPosition: edit.position, cameraTarget: edit.target, cameraFov: edit.fov };
  return pickBy(next, (value, key) => !isEqual(value, (base as Record<string, unknown>)[key])) as Diff;
};
const apply = (base: Presence, diff: Diff): Presence => assign(cloneDeep(base), cloneDeep(diff));

test("the shared presence fixture conforms to the generated schema and the generated parser", () => {
  const ajv = new Ajv({ strict: true });
  ajv.addKeyword("x-semio-state");
  const validate = ajv.compile(schema);
  const states: Presence[] = [fixture.default, ...Object.values<Presence>(fixture.final)];
  const peers: Record<string, Presence> = Object.fromEntries(fixture.peers.map((peer: string) => [peer, cloneDeep(fixture.default)]));
  for (const entry of fixture.script) {
    peers[entry.peer] = apply(peers[entry.peer], diffOf(peers[entry.peer], entry.set));
    states.push(peers[entry.peer]);
  }
  for (const state of states) {
    expect(validate(state), JSON.stringify(validate.errors)).toBe(true);
    expect(parseProcess3dPresence(state) as unknown).toEqual(state);
  }
  expect(validate({ ...fixture.default, activeUtilityId: "cut" })).toBe(false);
  expect(validate({ engagementInput: "" })).toBe(false);
  expect(() => parseProcess3dPresence({ ...fixture.default, cameraPosition: [1, 2] })).toThrow();
});

test("the sparse rows name exactly the members that change", () => {
  for (const row of fixture.sparse) {
    const touched = Object.keys(diffOf(fixture.default, row.set)).sort();
    expect(touched, row.name).toEqual([...row.touches].sort());
  }
});

test("every peer ends in the declared state with last-writer-wins per member", () => {
  const peers: Record<string, Presence> = Object.fromEntries(fixture.peers.map((peer: string) => [peer, cloneDeep(fixture.default)]));
  for (const entry of fixture.script) peers[entry.peer] = apply(peers[entry.peer], diffOf(peers[entry.peer], entry.set));
  expect(peers).toEqual(fixture.final);
});

test("coalesced, duplicated and partitioned delivery reach the sequential state", () => {
  for (const peer of fixture.peers as string[]) {
    const edits = fixture.script.filter((entry: { peer: string }) => entry.peer === peer);
    let local: Presence = cloneDeep(fixture.default);
    const diffs: Diff[] = [];
    for (const entry of edits) {
      const diff = diffOf(local, entry.set);
      diffs.push(diff);
      local = apply(local, diff);
    }
    const sequential = diffs.reduce(apply, cloneDeep(fixture.default) as Presence);
    expect(sequential).toEqual(local);
    expect(diffs.reduce(apply, sequential)).toEqual(sequential);
    const coalesced = diffs.reduce((all, diff) => assign(all, cloneDeep(diff)), {} as Diff);
    expect(apply(fixture.default, coalesced)).toEqual(sequential);
    const split = Math.floor(diffs.length / 2);
    const head = apply(fixture.default, diffs.slice(0, split).reduce((all, diff) => assign(all, diff), {} as Diff));
    expect(apply(head, diffs.slice(split).reduce((all, diff) => assign(all, diff), {} as Diff))).toEqual(sequential);
  }
});
