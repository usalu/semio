import {expect, test} from "bun:test";
import {JSDOM} from "jsdom";
import {Vector3} from "three";
import {readFirstVisitFrame} from "./first-visit-frame.ts";
import fixture from "./first-visit-frame.json";

test.each(fixture.cases)("first visit frame $name", row => {
  const {window} = new JSDOM(`<section data-world-geometry-revision="2"><canvas></canvas></section>`);
  try {
    const host = window.document.querySelector("section")!, canvas = host.querySelector("canvas")!;
    const pose = {...fixture.pose, target: row.coincident ? fixture.pose.position : fixture.pose.target};
    const distance = new Vector3().fromArray(pose.position).distanceTo(new Vector3().fromArray(pose.target));
    host.dataset.viewportCameraJson = JSON.stringify(pose);
    host.dataset.meshesJson = JSON.stringify(row.geometry ? fixture.meshes : []);
    canvas.getBoundingClientRect = () => new window.DOMRect(0, 0, row.width, row.height);
    if (row.fault) host.insertAdjacentHTML("beforeend", '<div role="alert" data-slot="world-canvas-fault"></div>');
    const oracle = row.width > 0 && row.height > 0 && row.geometry && distance > 0 && !row.fault;
    expect(oracle).toBe(row.ready);
    expect(readFirstVisitFrame(host)).toEqual(row.ready ? {camera: JSON.stringify(pose), revision: "2"} : null);
  } finally {window.close();}
});
