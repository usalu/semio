import assert from "node:assert/strict";
import { readFileSync, writeSync } from "node:fs";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(process.argv[2]);
const wasm = await import(pathToFileURL(join(root, "semio_puzzle.js")).href);
await wasm.default({ module_or_path: readFileSync(join(root, "semio_puzzle_bg.wasm")) });
const board = new wasm.BoardSession();
try {
  assert(board.loadBoardSnapshotJson(JSON.stringify({ schema: "board.ports.directed.v1", camera: { x: 0, y: 0, zoom: 1 }, nodes: [{ id: "alpha", nodeKind: "seed", x: 0, y: 0, shape: "circle", radius: 44, handles: [] }], edges: [] })));
  board.setSize(800, 600, 1);
  board.setCameraSilent(0, 0, 1);
  board.setWheelZoomActive(true);
  board.drainEventsJson();
  const before = JSON.parse(board.cameraJson());
  board.wheelScreen(400, 300, -100);
  const after = JSON.parse(board.cameraJson());
  const events = JSON.parse(board.drainEventsJson());
  writeSync(1, JSON.stringify({ before, after, events }) + "\n");
  assert(after.zoom > before.zoom);
  assert.deepEqual(events, []);
  board.setCamera(3, 5, 2);
  const set = JSON.parse(board.cameraJson());
  const published = JSON.parse(board.drainEventsJson());
  writeSync(1, JSON.stringify({ set, published }) + "\n");
  assert.deepEqual(set, { x: 3, y: 5, zoom: 2 });
  assert(published.some(event => event.name === "camera"));
  board.setCameraSilent(0, 0, 1);
  board.setActiveUtility("select");
  board.drainEventsJson();
  board.pointerDownScreen(400, 300, 0, false, false);
  board.pointerMoveScreen(480, 340, false, false, false);
  board.pointerUpScreen(480, 340, false, false, false);
  const drag = JSON.parse(board.drainEventsJson());
  writeSync(1, JSON.stringify({ drag }) + "\n");
  assert(drag.some(event => event.name === "nodeMove" && event.payload.id === "alpha" && event.payload.x === 80 && event.payload.y === 40));
  assert(drag.some(event => event.name === "gesture" && event.payload.kind === "drag" && event.payload.targets.includes("alpha") && event.payload.dx === 80 && event.payload.dy === 40));
} finally { board.free(); }
