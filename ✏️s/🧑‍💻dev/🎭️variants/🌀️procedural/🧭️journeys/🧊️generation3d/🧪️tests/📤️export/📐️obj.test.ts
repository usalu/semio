import { expect, test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { Mesh } from "three";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import { OBJExporter } from "three/examples/jsm/exporters/OBJExporter.js";
import { verifyBoxFilletObjV1 } from "./📐️obj.ts";

const bytes = (segments: number, radius: number, shift: number) => {
  const geometry = new RoundedBoxGeometry(2, 2, 2, segments, radius);
  geometry.translate(shift, 1, 1);
  const content = new TextEncoder().encode(new OBJExporter().parse(new Mesh(geometry)));
  geometry.dispose();
  return content;
};

test("the authored rounded box is admitted", () => {
  expect(() => verifyBoxFilletObjV1({ filename: "fillet.obj", content: bytes(24, 0.15, 1) })).not.toThrow();
});

test("wrong radius, bounds, tessellation, extension and empty files are refused", () => {
  for (const input of [
    { filename: "fillet.obj", content: bytes(24, 0.3, 1) },
    { filename: "fillet.obj", content: bytes(24, 0.15, 2) },
    { filename: "fillet.obj", content: bytes(2, 0.15, 1) },
    { filename: "fillet.stl", content: bytes(24, 0.15, 1) },
    { filename: "fillet.obj", content: new TextEncoder().encode("o empty\n") },
  ]) expect(() => verifyBoxFilletObjV1(input)).toThrow();
});
