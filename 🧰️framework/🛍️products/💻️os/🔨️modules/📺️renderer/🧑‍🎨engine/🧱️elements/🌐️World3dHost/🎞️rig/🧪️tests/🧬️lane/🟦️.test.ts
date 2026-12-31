/** 🧬️ Reading the rig lane: the neutral fixture, its faults, cycles and garbage; none of them throws. */
import { expect, test } from "bun:test";
import { readRigLane, rigProblemMessage } from "../../🧬️lane/🟦️.ts";
import { createRigPose, poseRig } from "../../🦴️pose/🟦️.ts";
import { laneOf } from "../🧰️build.ts";
import fixture from "../../🧫️fixtures/🎞️rig.json";

const read = (lane: unknown) => readRigLane(JSON.stringify(lane));

test("the fixture is clean and lasts as long as its latest key", () => {
  const { lane, problems } = read(laneOf(fixture));
  expect(problems).toEqual([]);
  expect(lane!.clips.map((clip) => [clip.id, clip.duration, clip.disabled])).toEqual([["animation-0", 2, null]]);
});

test("fixture samples", () => {
  const lane = read(laneOf(fixture)).lane!;
  const pose = createRigPose(lane);
  for (const sample of fixture.samples as readonly Record<string, any>[]) {
    poseRig(lane, pose, lane.clips[0]!, sample.time);
    const at = sample.node as number;
    const actual = sample.translation ? pose.translations.slice(at * 3, at * 3 + 3) : sample.rotation ? pose.rotations.slice(at * 4, at * 4 + 4) : sample.scale ? pose.scales.slice(at * 3, at * 3 + 3) : pose.weights[at]!;
    (sample.translation ?? sample.rotation ?? sample.scale ?? sample.weights).forEach((value: number, axis: number) => expect(actual[axis]!).toBeCloseTo(value, 6));
  }
});

for (const fault of fixture.faults) test(`disables the clip: ${fault.name}`, () => {
  const source = structuredClone(fixture) as any;
  Object.assign(source.clips[0].channels[fault.channel], fault.set);
  const { lane, problems } = read(laneOf(source));
  expect(lane!.clips[0]!.disabled).toBe(fault.code as never);
  expect(problems.map((problem) => problem.code)).toContain(fault.code as never);
  for (const locale of ["en", "de"]) expect(rigProblemMessage(lane!.clips[0]!.disabled!, locale).length).toBeGreaterThan(10);
});

test("a cycle breaks the hierarchy and disables the clips that reach it, without hanging", () => {
  const source = structuredClone(fixture) as any;
  source.nodes[fixture.cycle.node].parent = fixture.cycle.parent;
  const { lane, problems } = read(laneOf(source));
  expect(problems.map((problem) => problem.code)).toContain("hierarchy");
  expect(lane!.clips[0]!.disabled).toBe("node");
  expect([...lane!.order].sort()).toEqual([0, 1, 2, 3]);
});

test("a missing parent and a bad skin are reported", () => {
  const source = laneOf(fixture);
  source.nodes[3].parent = 44;
  source.skins = [{ joints: [0, 1], inverseBind: { f32: "" } }];
  source.bindings = [{ instance: "node-3-0", node: 3, skin: 0 }];
  const { lane, problems } = read(source);
  expect(problems.map((problem) => problem.code)).toEqual(expect.arrayContaining(["hierarchy", "skin", "node"]));
  expect([lane!.skins, lane!.bindings]).toEqual([[null], []]);
});

test("garbage never throws", () => {
  for (const json of ["{", "null", "3", "[]", '{"nodes":3}', '{"nodes":[null],"clips":[null],"skins":[7],"lights":[{}],"cameras":[{}]}']) expect(() => readRigLane(json)).not.toThrow();
  expect(readRigLane(undefined)).toEqual({ lane: null, problems: [] });
  expect(readRigLane("{").problems.map((problem) => problem.code)).toEqual(["lane"]);
});


test("instance offsets retain exact ownership and reject ambiguous or malformed records", () => {
  const source = laneOf(fixture);
  const matrix = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 2, 3, 4, 1];
  source.instanceOffsets = [
    { instance: "node-1-0@0", node: 1, matrix },
    { instance: "node-1-0@1", node: 1, matrix },
    { instance: "node-1-0@1", node: 1, matrix },
    { instance: "node-1-0@2", node: 1, matrix: [1, 2] },
    { instance: "node-1-0@3", node: 99, matrix },
  ];
  const result = read(source);
  expect([...result.lane!.instanceOffsets.keys()]).toEqual(["node-1-0@0"]);
  expect([...result.lane!.invalidInstanceOffsets].sort()).toEqual(["node-1-0@1", "node-1-0@2", "node-1-0@3"]);
  expect(result.problems.filter(problem => problem.code === "data").length).toBe(3);
});
