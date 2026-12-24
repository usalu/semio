/** 🧮️ three.js as the third-party reference of the annotation and construction plane fixtures. */
import { expect, test } from "bun:test";
import { Matrix4, Quaternion, Vector3 } from "three";
import anchors from "../🧫️fixtures/🗒️annotations/🔣️.json";
import planes from "../🧫️fixtures/🧭️work-plane/🔣️.json";

const vector = (value: readonly number[]) => new Vector3(value[0], value[1], value[2]);
const close = (found: Vector3, wanted: readonly number[]) => found.toArray().forEach((side, axis) => expect(side).toBeCloseTo(wanted[axis]!, 9));

test("dimension values agree with three", () => {
  for (const row of anchors.values) {
    const [a, b, c] = row.points.map(vector);
    const value = row.kind === "linear" ? Math.abs(b!.clone().sub(a!).dot(vector(row.axis))) : row.kind === "angular" ? b!.clone().sub(a!).angleTo(c!.clone().sub(a!)) : a!.distanceTo(b!);
    expect(value).toBeCloseTo(row.value, 9);
  }
});

test("anchors follow their object as three places them", () => {
  for (const anchor of anchors.anchors.filter((row) => row.objectId !== "")) {
    for (const move of anchor.follows) {
      const placed = new Matrix4().compose(vector(move.origin), new Quaternion().setFromAxisAngle(new Vector3(0, 0, 1), move.yaw), vector(move.scale));
      close(vector(anchor.fraction).multiply(vector(anchors.object.extent)).applyMatrix4(placed), move.position);
    }
  }
});

test("construction planes agree with three", () => {
  for (const row of planes.cases) {
    const x = vector(row.along).sub(vector(row.origin)).normalize();
    const y = vector(row.toward).sub(vector(row.origin)).addScaledVector(x, -vector(row.toward).sub(vector(row.origin)).dot(x)).normalize();
    const frame = new Matrix4().makeBasis(x, y, new Vector3().crossVectors(x, y)).setPosition(vector(row.origin));
    close(x, row.xAxis);
    close(y, row.yAxis);
    close(vector(row.probe).applyMatrix4(frame.invert()), row.local);
  }
});
