// @vitest-environment jsdom
/** 🐘️ 2,000 nodes, 4,000 wires and 200 frames: the layer draws, hit-tests and drags only what the view shows. */

import * as React from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { AnnotationLayer } from "../🖱️layer/🟦️.tsx";
import { annotationBox, nodeBoxes, overlaps, viewRect, type Annotation } from "../🟦️.ts";

afterEach(cleanup);

const nodes = Array.from({ length: 2000 }, (_, at) => ({ id: `n${at}`, x: (at % 50) * 200, y: Math.floor(at / 50) * 120, width: 100, height: 60 }));
const frames = Array.from({ length: 200 }, (_, at): Annotation => ({ id: `f${at}`, kind: "canvasFrame", x: (at % 10) * 1000 - 60, y: Math.floor(at / 10) * 240 - 60, width: 900, height: 200, text: `Frame ${at}`, color: "neutral" }));
const camera = { x: 400, y: 200, zoom: 1 };
const size = { w: 1200, h: 800 };
const layer = () => render(<AnnotationLayer capabilitiesJson={JSON.stringify({ annotations: frames })} nodes={nodes} selection={[]} camera={camera} size={size} editable language="en" request={null} onRequested={() => {}} onEdit={() => {}} />);
const seen = () => frames.filter((frame) => overlaps(annotationBox(frame), viewRect(camera, size)));

describe("annotations at scale", () => {
  it("draws and hit-tests exactly the frames a full scan finds in view", () => {
    const { container } = layer();
    const drawn = [...container.querySelectorAll("[data-annotation]")].map((element) => element.getAttribute("data-annotation")!).sort();
    expect(drawn).toEqual(seen().map((frame) => frame.id).sort());
    expect(drawn.length).toBeLessThan(12);
    expect(container.querySelectorAll("[data-annotation-handle]")).toHaveLength(drawn.length);
  });

  it("outlines only the carried nodes the view shows while a frame is dragged", () => {
    const { container } = layer();
    const handle = container.querySelector('[data-annotation-handle="f0"]')!;
    fireEvent(handle, new MouseEvent("pointerdown", { bubbles: true, button: 0, clientX: 0, clientY: 0 }));
    fireEvent(handle, new MouseEvent("pointermove", { bubbles: true, clientX: 30, clientY: 20 }));
    const carried = container.querySelectorAll("[data-annotation-carried]");
    expect(carried.length).toBeGreaterThan(0);
    const inView = nodeBoxes(nodes).filter((box) => overlaps({ ...box, left: box.left + 30, top: box.top + 20 }, viewRect(camera, size))).length;
    expect(carried.length).toBeLessThanOrEqual(inView);
  });
});
