import { expect, test } from "bun:test";
import sphere from "../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json";
import cone from "../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cone.json";
import { decodePayload } from "./🟦️.ts";
import precision from "./🌐️sphere/🧪️tests/precision.json";

const decode = (value: unknown) => decodePayload(new TextEncoder().encode(JSON.stringify(value)));
test("only certified collapsed sphere poles are omitted from drawable edges", () => {
  const certified = decode(sphere);
  expect(certified.edges.map(edge => edge.id)).toEqual(["3"]);
  expect(certified.edges[0]!.periodicSeam).toBe(true);
  expect(certified.sphere).toEqual({ frame: sphere.surfaces[0]!.frame, radius: 1 });
  expect(decode(cone).edges.map(edge => edge.id)).toEqual(["3", "4"]);
  const invalid = structuredClone(sphere);
  invalid.vertices[0]!.position[2] = -0.75;
  expect(() => decode(invalid)).toThrow();
  const direct = { version: 1, edges: [{ id: "bad", curve: { kind: "line", origin: [0,0,0], direction: [0,0,0], range: [0,1] } }] };
  expect(() => decode(direct)).toThrow();
});


test("authored wire remains visible and cannot assert a certified seam", () => {
  const edge = { id: "wire", curve: { kind: "line", origin: [0,0,0], direction: [1,0,0], range: [0,1] } };
  const payload = decode({ version: 1, edges: [edge] });
  expect(() => decode({ version: 1, edges: [{ ...edge, periodicSeam: true }] })).toThrow();
  expect(payload.edges).toHaveLength(1);
  expect(payload.edges[0]!.id).toBe("wire");
  expect(payload.edges[0]!.periodicSeam).toBeUndefined();
  expect(() => decode({ version: 1, sphere: { center: [0,0,0], radius: 1 }, edges: [] })).toThrow();
});

test.each(precision)("$name", ({ translationX, certified }) => {
  const moved = structuredClone(sphere);
  for (const vertex of moved.vertices) vertex.position[0] += translationX;
  for (const curve of moved.curves3) {
    if (curve.frame) curve.frame.origin[0] += translationX;
    if (curve.origin) curve.origin[0] += translationX;
  }
  moved.surfaces[0]!.frame.origin[0] += translationX;
  const decoded = decode(moved);
  expect(decoded.edges.map(edge => edge.id)).toEqual(["3"]);
  expect(decoded.sphere).toEqual(certified ? { frame: moved.surfaces[0]!.frame, radius: 1 } : undefined);
  expect(decoded.edges[0]!.periodicSeam).toBe(certified ? true : undefined);
});
