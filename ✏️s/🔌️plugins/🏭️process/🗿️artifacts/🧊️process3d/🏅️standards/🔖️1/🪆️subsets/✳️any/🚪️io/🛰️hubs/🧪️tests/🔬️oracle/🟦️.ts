/** 🔮️ `manifold-3d`, an independent solid modeller, reproduces the volumes and boxes of the neutral hub vectors. */
import assert from "node:assert/strict";
import Module from "manifold-3d";
import fixture from "../../🧫️fixtures/🔣️.json" with { type: "json" };

export async function testProcess3dHubVectors(): Promise<void> {
  const wasm = await Module();
  wasm.setup();
  const { Manifold } = wasm;
  const cylinder = (radius: number, height: number, centre: number[]) => Manifold.cylinder(height, radius, radius, 512, true).translate(centre as [number, number, number]);
  const near = (actual: ArrayLike<number>, expected: number[]) => expected.forEach((value, axis) => assert.ok(Math.abs(actual[axis] - value) < 1e-4, `${actual[axis]} != ${value}`));
  const { stock, drill, volume, boundingBox } = fixture.drilledCylinder;
  const drilled = cylinder(stock.radius, stock.height, stock.position).subtract(cylinder(drill.radius, drill.depth, drill.position));
  assert.ok(Math.abs(drilled.volume() - volume) < volume * 1e-3, `${drilled.volume()} != ${volume}`);
  near(drilled.boundingBox().min, boundingBox.min);
  near(drilled.boundingBox().max, boundingBox.max);
  const box = fixture.box;
  const solid = Manifold.cube(box.max.map((value, axis) => value - box.min[axis]) as [number, number, number]).translate(box.min as [number, number, number]);
  assert.ok(Math.abs(solid.volume() - box.volume) < 1e-9);
  near(solid.boundingBox().max, box.max);
  console.log("process3d hub vectors agree with manifold-3d");
}

if (import.meta.main) await testProcess3dHubVectors();
