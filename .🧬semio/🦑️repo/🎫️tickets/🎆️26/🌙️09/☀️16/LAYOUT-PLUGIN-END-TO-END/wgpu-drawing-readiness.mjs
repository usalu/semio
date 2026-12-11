/** 🧭 Checks the mounted Blueprint scene and its canvas pointer target. */
import assert from "node:assert/strict";

export function drawingReadinessScene(structure, owner, canvas) {
  assert.equal(structure.windowId, owner, "Blueprint structure belongs to the active owner");
  const scenes = structure.nodes.filter(node => node.kind === "componentScene" && node.visible && node.path.includes("blueprint"));
  assert.equal(scenes.length, 1, "one visible Blueprint scene");
  const rect = scenes[0].rect;
  assert.ok(Array.isArray(rect) && rect.length === 4 && rect.every(Number.isFinite), "finite Blueprint bounds");
  const [x, y, width, height] = rect;
  assert.ok(width >= 240 && height >= 180, "Blueprint has room for a gesture");
  assert.ok(canvas && [canvas.x, canvas.y, canvas.width, canvas.height].every(Number.isFinite), "canvas bounds");
  const point = [x + width / 2, y + height / 2];
  assert.ok(point[0] >= canvas.x && point[0] < canvas.x + canvas.width && point[1] >= canvas.y && point[1] < canvas.y + canvas.height, "Blueprint center lies on the canvas");
  return { rect, point };
}
