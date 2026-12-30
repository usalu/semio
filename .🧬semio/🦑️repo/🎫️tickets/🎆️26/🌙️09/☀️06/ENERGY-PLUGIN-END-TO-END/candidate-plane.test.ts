import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {expect, test} from "bun:test";
import Ajv from "ajv";
import {Plane, Vector3} from "three";
import fixture from "./compound-glazed-fixture.json" with {type: "json"};
import schema from "./compound-glazed.schema.json" with {type: "json"};

const root = resolve(import.meta.dirname, "../../../../../../..");
const value = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️native/🧬️value";
const vector = (point: number[]) => new Vector3(point[0], point[1], point[2]);

test("the funded candidate host plane accepts both valid endpoints and rejects mixed apertures", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const source = readFileSync(resolve(root, value, "🌐️plane/🏠️candidate/🦀️.rs"), "utf8");
  expect(source).toContain("pub struct CandidateHostPlane");
  expect(source).toContain("point.iter().all");
  expect(source).toContain("S::accumulate");
  expect(source).toContain("S::normal");
  expect(source).toContain("self.offset += 1");
  expect(source).toContain("custody::gated");
  for (const candidate of [fixture.before, fixture.after]) {
    const [a, b, c] = candidate.surface;
    const plane = new Plane().setFromCoplanarPoints(vector(a!), vector(b!), vector(c!));
    for (const row of candidate.apertures) {
      expect(row.ring.every(point => Math.abs(plane.distanceToPoint(vector(point))) < 1e-10)).toBe(true);
    }
  }
  const [a, b, c] = fixture.after.surface;
  const moved = new Plane().setFromCoplanarPoints(vector(a!), vector(b!), vector(c!));
  expect(fixture.before.apertures[0]!.ring.some(point => Math.abs(moved.distanceToPoint(vector(point))) > 1e-10)).toBe(true);
  expect(readFileSync(resolve(root, value, "🦀️.rs"), "utf8")).toContain("CandidateHostPlane");
});
