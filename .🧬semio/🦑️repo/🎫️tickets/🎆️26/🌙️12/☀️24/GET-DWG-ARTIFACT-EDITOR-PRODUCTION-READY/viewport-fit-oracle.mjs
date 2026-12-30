import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Box2, OrthographicCamera, Vector2, Vector3 } from "three";

const {viewport} = JSON.parse(await readFile(process.argv[2],"utf8"));
const {corners, modelBounds, center, width, height, viewCenter, viewHeight} = viewport;
const paper = new Box2().setFromPoints(corners.map(point => new Vector2(...point)));
const model = new Box2().setFromPoints([new Vector2(...modelBounds.slice(0,2)), new Vector2(...modelBounds.slice(2))]);
assert.deepEqual(paper.getCenter(new Vector2()).toArray(), center.slice(0,2));
assert.deepEqual(paper.getSize(new Vector2()).toArray(), [width,height]);
assert.deepEqual(model.getCenter(new Vector2()).toArray(),viewCenter);
const halfHeight = viewHeight / 2;
const halfWidth = halfHeight * width / height;
const camera = new OrthographicCamera(-halfWidth,halfWidth,halfHeight,-halfHeight,0.1,100);
camera.position.set(...viewCenter,10);
camera.updateMatrixWorld(true);
const projected = [model.min,model.max].map(point => new Vector3(point.x,point.y,0).project(camera));
for (const point of projected) assert.ok(Math.max(Math.abs(point.x),Math.abs(point.y)) <= 1+1e-8);
assert.ok(Math.abs(Math.max(...projected.flatMap(point=>[Math.abs(point.x),Math.abs(point.y)]))-1) < 1e-8);
console.log("Three.js verified viewport fit, paper center, and model center");

const {viewportClipBatch: batch} = JSON.parse(await readFile(process.argv[3],"utf8"));
const bounds = new Box2(new Vector2(-batch.paper[0]/2,-batch.paper[1]/2), new Vector2(batch.paper[0]/2,batch.paper[1]/2));
const scale = batch.paper[1]/batch.viewHeight;
const visible = [];
for (let index=0; index<batch.count; index++) {
  const endpoints = batch.visible.includes(index) ? batch.inside : batch.outside;
  const lineBounds = new Box2().setFromPoints(endpoints.map(([x,y])=>new Vector2(x,y).multiplyScalar(scale)));
  if (!lineBounds.intersectsBox(bounds)) continue;
  visible.push(index);
  lineBounds.intersect(bounds);
  assert.deepEqual([...lineBounds.min.toArray(),...lineBounds.max.toArray()],batch.clippedBounds);
}
assert.deepEqual(visible,batch.visible);
console.log("Three.js verified clipping across full viewport batches and the tail");

const moved = new Vector2(...viewport.movedCenter);
const oldCorner = moved.sub(paper.getSize(new Vector2()).divideScalar(2));
const resized = new Box2().setFromPoints([oldCorner,new Vector2(...viewport.resizedCorner)]);
assert.deepEqual(resized.getCenter(new Vector2()).toArray(),viewport.resizedCenter.slice(0,2));
assert.deepEqual(resized.getSize(new Vector2()).toArray(),viewport.resizedSize);
assert.equal(resized.getSize(new Vector2()).y / viewport.resizeScale, viewport.resizedViewHeight);
console.log("Three.js verified viewport grip resize keeps the opposite corner and paper scale");

const translated = new Vector2(...center.slice(0,2)).add(new Vector2(...viewport.moveDelta));
assert.deepEqual(translated.toArray(), viewport.translatedCenter.slice(0,2));
const duplicate = translated.clone().add(new Vector2(...viewport.copyDelta));
assert.deepEqual(duplicate.toArray(), viewport.copiedCenter.slice(0,2));
const shiftedPaper = paper.clone().translate(new Vector2(...viewport.moveDelta));
const copiedPaper = shiftedPaper.clone().translate(new Vector2(...viewport.copyDelta));
assert.deepEqual(copiedPaper.getSize(new Vector2()).toArray(), [width,height]);
assert.deepEqual(copiedPaper.getCenter(new Vector2()).toArray(), viewport.copiedCenter.slice(0,2));
console.log("Three.js verified viewport move and copy preserve paper dimensions");
