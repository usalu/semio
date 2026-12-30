import { expect, test } from "bun:test";
import sphere from "../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json";
import cone from "../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cone.json";
import { decodePayload } from "./🟦️.ts";

const decode = (value: unknown) => decodePayload(new TextEncoder().encode(JSON.stringify(value)));
test("only certified collapsed sphere poles are omitted from drawable edges", () => {
  const certified = decode(sphere);
  expect(certified.edges.map(edge => edge.id)).toEqual(["3"]);
  expect(certified.edges[0]!.periodicSeam).toBe(true);
  expect(certified.sphere).toEqual({ center: [0,0,0], radius: 1 });
  expect(decode(cone).edges.map(edge => edge.id)).toEqual(["3", "4"]);
  const invalid = structuredClone(sphere);
  invalid.vertices[0]!.position[2] = -0.75;
  expect(() => decode(invalid)).toThrow();
  const direct = { version: 1, edges: [{ id: "bad", curve: { kind: "line", origin: [0,0,0], direction: [0,0,0], range: [0,1] } }] };
  expect(() => decode(direct)).toThrow();
});


test("authored wire remains visible and cannot assert a certified seam", () => {
  const payload = decode({ version: 1, edges: [{ id: "wire", periodicSeam: true, curve: { kind: "line", origin: [0,0,0], direction: [1,0,0], range: [0,1] } }] });
  expect(payload.edges).toHaveLength(1);
  expect(payload.edges[0]!.id).toBe("wire");
  expect(payload.edges[0]!.periodicSeam).toBeUndefined();
  expect(() => decode({ version: 1, sphere: { center: [0,0,0], radius: 1 }, edges: [] })).toThrow();
});
