import test from "node:test";
import assert from "node:assert/strict";
import { createCoverageController, coverageCsv } from "./coverage.mjs";
import { createDefaultScene, coverageRow } from "./engine.mjs";

test("coverage progresses, cancels stale workers and caches complete grids", () => {
  const workers = [];
  class MockWorker {
    constructor() {
      workers.push(this);
    }
    postMessage(data) {
      this.request = data;
    }
    terminate() {
      this.terminated = true;
    }
    send(data) {
      this.onmessage({ data: { ...data, id: this.request.id } });
    }
  }
  const scene = createDefaultScene(),
    source = scene.sources[0].id,
    grid = { height: 1.2, columns: 2, rows: 2 };
  let latest;
  const controller = createCoverageController({ WorkerClass: MockWorker, onUpdate: (value) => (latest = value) });
  controller.start(scene, source, grid);
  const old = workers[0];
  old.send({ type: "row", row: 0, cells: coverageRow(scene, source, grid, 0) });
  assert.equal(latest.rows.filter(Boolean).length, 1);
  controller.start(scene, source, grid);
  assert.equal(old.terminated, true);
  old.send({ type: "done" });
  assert.equal(latest.status, "running");
  const current = workers[1];
  current.send({ type: "row", row: 0, cells: coverageRow(scene, source, grid, 0) });
  current.send({ type: "row", row: 1, cells: coverageRow(scene, source, grid, 1) });
  current.send({ type: "done" });
  assert.equal(latest.status, "done");
  controller.start(scene, source, grid);
  assert.equal(workers.length, 2);
  assert.equal(latest.status, "done");
  controller.start(scene, source, { ...grid, height: 1.3 });
  controller.cancel();
  assert.equal(latest.status, "cancelled");
  assert.equal(workers[2].terminated, true);
});

test("coverage CSV exports every point, height, metrics and blank unavailable values", () => {
  const result = {
    status: "done",
    grid: { height: 1.5, columns: 2, rows: 1 },
    rows: [
      [
        { x: 1, y: 2, relativeDirectLevel: -3, directToReverberant: null, clarity50: 0 },
        { x: 3, y: 2, relativeDirectLevel: null, directToReverberant: 4.5, clarity50: null },
      ],
    ],
  };
  const lines = coverageCsv(result).split("\r\n");
  assert.equal(lines.length, 3);
  assert.match(lines[0], /direct level.*DRR.*C50/);
  assert.equal(lines[1], '"1","2","1.5","-3","","0"');
  assert.equal(lines[2], '"3","2","1.5","","4.5",""');
  assert.throws(() => coverageCsv({ ...result, status: "running" }));
  assert.throws(() => coverageCsv({ ...result, rows: [null] }));
});
