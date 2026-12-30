import { mock } from "bun:test";
const unavailable = () => { throw Error("shared geometry outside Draw Canvas2d test"); };
const geometry = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep";
mock.module(geometry + "/🪈️cylinder/🟦️.ts", () => ({ recognizeCylinder: unavailable }));
mock.module(geometry + "/✂️half-space/🟦️.ts", () => ({ trimBezier: unavailable }));
import * as canvas from "./draw-preview-framework-fixture-dec30.mjs";
mock.module("@semio-tech/framework", () => canvas);

const hostPorts = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports";
mock.module(hostPorts + "/🖋️drawing/✂️section/🪈️cylinder/🟦️.ts", () => ({ analyticSectionBodies: unavailable }));
