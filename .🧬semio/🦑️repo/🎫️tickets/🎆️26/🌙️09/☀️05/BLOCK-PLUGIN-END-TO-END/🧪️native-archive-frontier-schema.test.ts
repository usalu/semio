import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "./🔣️native-archive-frontier.schema.json";
import fixture from "./🔣️native-archive-frontier.json";
const validate = new Ajv2020().compile(schema);
test("committed frontier shape is bounded and typed", () => {
 expect(validate(fixture)).toBe(true);
 for (const bad of [
  { ...fixture, revision: "self-asserted" },
  { ...fixture, parentRoots: [{ ...fixture.parentRoots[0], kind: "unknown" }] },
  { ...fixture, parentRoots: [{ ...fixture.parentRoots[0], bytes: -1 }] },
  { ...fixture, members: Array(1025).fill(fixture.members[0]) },
  { ...fixture, owner: "guest" },
 ]) expect(validate(bad)).toBe(false);
});
