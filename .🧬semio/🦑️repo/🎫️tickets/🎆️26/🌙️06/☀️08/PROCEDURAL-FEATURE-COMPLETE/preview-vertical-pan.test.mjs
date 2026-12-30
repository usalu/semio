import { test, expect } from "bun:test";
import fixture from "./preview-vertical-pan-fixture.json" with { type: "json" };
import { verticalPanGesture } from "./preview-vertical-pan.mjs";
test("vertical pan is in the image and viewport at a fixed x",()=>{for(const row of fixture) expect(verticalPanGesture(row.bounds,row.viewport)).toEqual(row.gesture);});
