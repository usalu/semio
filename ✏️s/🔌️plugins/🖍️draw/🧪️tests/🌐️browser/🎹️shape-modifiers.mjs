/** 🎹️ Verifies the geometry and exported pixels of keyboard-drawn rectangles. */
import assert from "node:assert/strict";
import { DOMMatrix } from "@napi-rs/canvas";
import fixture from "./🎹️shape-modifiers.json" with { type: "json" };

export { fixture as keyboardShapeFixtureV1 };

export function keyboardShapeBoundsV1(document) {
  assert.equal(document.layers?.length, 1, "Expected exactly one saved keyboard rectangle");
  const { rect, transform } = document.layers[0];
  assert(rect && transform, "The saved layer must be a rectangle with a transform");
  const { x, y, width, height } = rect, { x: tx, y: ty, scaleX, scaleY, shear, rotation } = transform;
  assert([x, y, width, height, tx, ty, scaleX, scaleY, shear, rotation].every(Number.isFinite));
  assert(width > 0 && height > 0 && scaleX > 0 && scaleY > 0 && shear === 0 && rotation === 0, "Test rectangle must be nondegenerate and axis-aligned");
  const transformMatrix = new DOMMatrix([scaleX, 0, 0, scaleY, tx, ty]);
  const points = [[x,y],[x+width,y],[x+width,y+height],[x,y+height]].map(([x,y])=>transformMatrix.transformPoint({x,y}));
  return [Math.min(...points.map(point=>point.x)),Math.min(...points.map(point=>point.y)),Math.max(...points.map(point=>point.x)),Math.max(...points.map(point=>point.y))];
}

function assertNear(actual, expected, tolerance, label) {
  assert(actual.length === expected.length && actual.every((value,index)=>Number.isFinite(value)&&Math.abs(value-expected[index])<=tolerance),
    label + ": expected " + expected.join(", ") + ", got " + actual.join(", "));
}

export function assertKeyboardShapeBoundsV1(plain, modified) {
  const [left,top,right,bottom]=plain, width=right-left, height=bottom-top;
  assert(width>0&&height>0,"The keyboard drag must draw a nonempty rectangle");
  const side=Math.max(width,height), tolerance=side*fixture.tolerance;
  assertNear([width/height],[fixture.moves.right/fixture.moves.down],fixture.tolerance,"Free keyboard drag aspect");
  const expected={
    free:plain,
    square:[left,top,left+side,top+side],
    centered:[left-width,top-height,right,bottom],
    "centered-square":[left-side,top-side,left+side,top+side],
  };
  for(const {name} of fixture.modes)assertNear(modified[name],expected[name],tolerance,name+" keyboard rectangle");
}

export function assertKeyboardShapePixelsV1(bounds, pixels, name) {
  const [left,top,right,bottom]=bounds;
  const width=pixels.right-pixels.left+1,height=pixels.bottom-pixels.top+1;
  const aspect=(right-left)/(bottom-top);
  assert(width>=10&&height>=10,name+" must have enough solid exported pixels to measure");
  assertNear([width/height],[aspect],2*(1+aspect)/height,name+" exported PNG aspect");
}
