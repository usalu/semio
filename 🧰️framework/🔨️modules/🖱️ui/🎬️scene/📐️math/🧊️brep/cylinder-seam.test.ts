import { expect, test } from "bun:test";
import cylinder from "../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json";
import { decodePayload } from "./🟦️.ts";

const decode = (value: unknown) => decodePayload(new TextEncoder().encode(JSON.stringify(value)));
test("only a certified cylinder with opposing seam coedges marks its periodic seam", () => {
  const valid = decode(cylinder);
  expect(valid.edges.filter(edge => edge.periodicSeam).map(edge => edge.id)).toEqual(["5"]);
  expect(valid.edges).toHaveLength(3);
  const inconsistent = structuredClone(cylinder);
  inconsistent.loops[2]!.coedges[3]!.forward = true;
  expect(() => decode(inconsistent)).toThrow();
  const partial = structuredClone(cylinder);
  partial.curves2[2]!.direction[0] = 0.1;
  expect(decode(partial).edges.every(edge => !edge.periodicSeam)).toBe(true);
});
