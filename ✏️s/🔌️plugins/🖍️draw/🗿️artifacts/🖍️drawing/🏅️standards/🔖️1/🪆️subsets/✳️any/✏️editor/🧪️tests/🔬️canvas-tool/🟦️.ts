/** 🎯️ Three.js independently validates the transformed selection fixture. */
import { expect, test } from "bun:test";
import { DOMMatrix } from "@napi-rs/canvas";
import { Box2, CubicBezierCurve, Line3, Matrix3, ShapeUtils, Vector2, Vector3 } from "three";
import keyboardGroup from "../🧫️fixtures/🔷️keyboard-group.json";
import fixture from "../🧫️fixtures/🎯️selection/🔣️.json";
import shapeDrags from "../🧫️fixtures/🔷️shape-drags/🔣️.json";
import toolGestures from "../🧫️fixtures/✍️tool-gestures/🔣️.json";

test("nested curve selection agrees with independent transformed geometry", () => {
  const start = fixture.segments[0]!.to!;
  const segment = fixture.segments[1]!;
  const curve = new CubicBezierCurve(new Vector2(...start),new Vector2(...segment.ctrl1!),new Vector2(...segment.ctrl2!),new Vector2(...segment.to!));
  for (const item of fixture.cases) {
    const [x,y,sx,sy,rotation] = item.parent as [number,number,number,number,number];
    const matrix = new Matrix3().set(sx*Math.cos(rotation),-sy*Math.sin(rotation),x,sx*Math.sin(rotation),sy*Math.cos(rotation),y,0,0,1);
    const contour=curve.getPoints(1000).map(point=>point.applyMatrix3(matrix)),point=new Vector2(item.point[0],item.point[1]);
    const cross=(a:Vector2,b:Vector2)=>(b.x-a.x)*(point.y-a.y)-(b.y-a.y)*(point.x-a.x);
    const painted=ShapeUtils.triangulateShape(contour,[]).some(face=>{const [a,b,c]=face.map(index=>contour[index]!);const signs=[cross(a!,b!),cross(b!,c!),cross(c!,a!)];return signs.every(v=>v>=0)||signs.every(v=>v<=0);});
    const controls = "includeControls" in item && item.includeControls === true && [segment.ctrl1!,segment.ctrl2!].some(point => new Vector2(point[0],point[1]).applyMatrix3(matrix).distanceTo(new Vector2(item.point[0],item.point[1])) < 1e-10);
    const selected = !("visible" in item && item.visible === false) && !("locked" in item && item.locked === true) && (controls || painted);
    expect(selected).toBe(item.selected);
  }
});

/** 🔷️ Three.js independently derives the geometry every shape drag of the shared fixture commits. */
test("shape drags agree with independent box and line geometry", () => {
  for (const item of shapeDrags.cases) {
    if (!item.commits) continue;
    if (!item.geometry) throw new Error(`Missing expected geometry for ${item.name}`);
    const start = new Vector2(item.start[0]!, item.start[1]!), end = new Vector2(item.end[0]!, item.end[1]!);
    const box = new Box2().setFromPoints([start, end]);
    const size = box.getSize(new Vector2()), center = box.getCenter(new Vector2());
    const derived = item.shapeKind === "rect" ? [box.min.x, box.min.y, size.x, size.y]
      : item.shapeKind === "ellipse" ? [center.x, center.y, size.x / 2, size.y / 2]
      : (() => { const line = new Line3(new Vector3(start.x, start.y, 0), new Vector3(end.x, end.y, 0)); return [line.start.x, line.start.y, line.end.x, line.end.y]; })();
    expect(derived).toEqual(item.geometry);
  }
});

/** ✍️ Three.js independently derives the drag box every Shift and Alt gesture of the shared fixture draws into. */
test("constrained and centred drags agree with independent vector geometry", () => {
  for (const item of toolGestures.cases) {
    const start = new Vector2(item.start[0]!, item.start[1]!), delta = new Vector2(item.end[0]!, item.end[1]!).sub(start);
    if (item.shift && item.utility === "shapeLine") delta.set(delta.length(), 0).rotateAround(new Vector2(), Math.round(Math.atan2(item.end[1]! - start.y, item.end[0]! - start.x) / (Math.PI / 4)) * (Math.PI / 4));
    else if (item.shift) { const side = Math.max(Math.abs(delta.x), Math.abs(delta.y)); delta.set(delta.x < 0 ? -side : side, delta.y < 0 ? -side : side); }
    const corners = [item.alt ? start.clone().sub(delta) : start, start.clone().add(delta)];
    corners.forEach((corner, index) => {
      expect(corner.x).toBeCloseTo(item.corners[index]![0]!, 9);
      expect(corner.y).toBeCloseTo(item.corners[index]![1]!, 9);
    });
  }
});

/** 🔷️ Canvas independently inverts the entered group transform for keyboard-created shapes. */
test("keyboard shape group transform agrees with DOMMatrix", () => {
  const inverse = new DOMMatrix(keyboardGroup.parentMatrix).inverse();
  [inverse.a, inverse.b, inverse.c, inverse.d, inverse.e, inverse.f].forEach((value, index) => expect(value).toBeCloseTo(keyboardGroup.expectedLocalMatrix[index]!, 12));
});
