/** 🧪️ The camera law against recorded wheel and pinch sequences, with d3-zoom as the independent transform. */

import { zoomIdentity } from "d3-zoom";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { createGraphCameraDriver, createGraphWheelClassifier, graphWheelCamera, graphWheelZoomFactor, NODE_GRAPH_ZOOM_MAX, NODE_GRAPH_ZOOM_MIN, revealGraphRect, zoomGraphCameraAt, type GraphCamera } from "../🟦️.ts";

const size = fixture.size;
const close = (actual: GraphCamera, expected: GraphCamera) => {
  expect(actual.x).toBeCloseTo(expected.x, 3);
  expect(actual.y).toBeCloseTo(expected.y, 3);
  expect(actual.zoom).toBeCloseTo(expected.zoom, 3);
};

describe("node graph camera", () => {
  it("has the one zoom range", () => expect({ min: NODE_GRAPH_ZOOM_MIN, max: NODE_GRAPH_ZOOM_MAX }).toEqual(fixture.range));

  it.each(fixture.gestures)("$name", (gesture) => {
    const classify = createGraphWheelClassifier();
    const kinds: string[] = [];
    let camera: GraphCamera = gesture.start;
    for (const event of gesture.events) {
      const kind = classify(event);
      kinds.push(kind);
      camera = graphWheelCamera(camera, size, gesture.at, event, kind);
    }
    expect(kinds).toEqual(gesture.kinds);
    close(camera, gesture.camera);
  });

  it("zooms about the pointer exactly as d3-zoom does", () => {
    for (const gesture of fixture.gestures) {
      for (const factor of [1.2, 0.8, 1.05]) {
        const from = gesture.start.zoom < 1 ? { ...gesture.start, zoom: 1 } : gesture.start.zoom > 6 ? { ...gesture.start, zoom: 2 } : gesture.start;
        const oracle = zoomIdentity.translate(size.width / 2 - from.x * from.zoom, size.height / 2 - from.y * from.zoom).scale(from.zoom);
        const world = oracle.invert([gesture.at.x, gesture.at.y]);
        const next = zoomGraphCameraAt(from, size, gesture.at, factor);
        const after = zoomIdentity.translate(size.width / 2 - next.x * next.zoom, size.height / 2 - next.y * next.zoom).scale(next.zoom);
        const point = after.apply(world);
        expect(point[0]).toBeCloseTo(gesture.at.x, 6);
        expect(point[1]).toBeCloseTo(gesture.at.y, 6);
      }
    }
  });

  it("zooms a pinch by the same total however finely it is sampled", () => {
    const sample = (deltaY: number) => ({ deltaX: 0, deltaY, deltaMode: 0, ctrlKey: true, metaKey: false, timeStamp: 0 });
    expect(graphWheelZoomFactor(sample(-4), "pinch") ** 5).toBeCloseTo(graphWheelZoomFactor(sample(-20), "pinch"), 9);
  });

  it.each(fixture.reveals)("$name", (reveal) => close(revealGraphRect(reveal.camera, size, reveal.box, reveal.occluders), reveal.expected));

  it("applies the steps of one gesture in order over one read of the camera", async () => {
    let reads = 0;
    const written: GraphCamera[] = [];
    const driver = createGraphCameraDriver({ read: async () => ((reads += 1), { x: 0, y: 0, zoom: 1 }), write: (camera) => written.push(camera) });
    driver.apply((camera) => ({ ...camera, x: camera.x + 1 }));
    driver.apply((camera) => ({ ...camera, x: camera.x * 10 }));
    await Promise.resolve();
    await Promise.resolve();
    driver.apply((camera) => ({ ...camera, x: camera.x + 1 }));
    expect(reads).toBe(1);
    expect(written.map((camera) => camera.x)).toEqual([10, 11]);
    driver.reset();
    driver.apply((camera) => camera);
    expect(reads).toBe(2);
  });
});
