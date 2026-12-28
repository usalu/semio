/** 🧭️ View poses against a three.js camera looking along them, the shortest turn and the keys. */
import { expect, test } from "vitest";
import { PerspectiveCamera, Vector3 } from "three";
import fixture from "./🔣️.json" with { type: "json" };
import { createTerrainCompassStore, terrainFlightPose, terrainHeadingDegrees, terrainPose, terrainPosePosition, terrainViewForChord, terrainViewPose, type TerrainVector, type TerrainViewId } from "../🟦️.ts";

const from = terrainPose(fixture.from.position as unknown as TerrainVector, fixture.from.target as unknown as TerrainVector);

test("each view keeps target and distance and a three.js camera there faces the asked way", () => {
  for (const row of fixture.views) {
    const pose = terrainViewPose(from, row.view as TerrainViewId);
    expect(pose.heading, row.view).toBeCloseTo(row.heading, 6);
    expect(pose.tilt, row.view).toBeCloseTo(row.tilt ?? from.tilt, 3);
    const position = new Vector3(...(terrainPosePosition(pose) as [number, number, number]));
    const camera = new PerspectiveCamera();
    camera.up.set(0, 0, 1);
    camera.position.copy(position);
    camera.lookAt(...(pose.target as [number, number, number]));
    camera.updateMatrixWorld();
    expect(position.distanceTo(new Vector3(...(pose.target as [number, number, number])))).toBeCloseTo(from.distance, 6);
    const forward = camera.getWorldDirection(new Vector3());
    const up = new Vector3().setFromMatrixColumn(camera.matrixWorld, 1);
    const heading = terrainHeadingDegrees(forward.toArray(), up.toArray());
    expect(Math.min(heading, 360 - heading, Math.abs(heading - row.heading)), row.view).toBeLessThan(row.heading === 0 ? 0.1 : 360);
    if (row.heading !== 0) expect(heading).toBeCloseTo(row.heading, 4);
  }
});

test("a flight turns the short way and ends on the asked pose", () => {
  const { turn } = fixture;
  const start = { ...from, heading: turn.from };
  const end = { ...from, heading: turn.to };
  expect(terrainFlightPose(start, end, 0.5).heading).toBeCloseTo(turn.half, 9);
  expect(terrainFlightPose(start, end, 1)).toEqual(end);
});

test("chords name views and the store reports whole degrees once", () => {
  for (const { code, shiftKey, view } of fixture.chords) expect(terrainViewForChord({ code, shiftKey }), code).toBe(view);
  const store = createTerrainCompassStore();
  const asked: TerrainViewId[] = [];
  let turns = 0;
  store.subscribe(() => turns += 1);
  const leave = store.pilot((view) => asked.push(view));
  store.turn(89.7);
  store.turn(90.2);
  store.fly("east");
  leave();
  store.fly("west");
  expect([turns, store.heading(), asked]).toEqual([1, 90, ["east"]]);
});
