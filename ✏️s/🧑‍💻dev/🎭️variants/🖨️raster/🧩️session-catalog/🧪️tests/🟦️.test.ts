import { expect, test } from "bun:test";
import Ajv from "ajv";
import { preparedLocalSiteCatalogV1 } from "../../../../🧩️catalog/🧭️session/🟦️.ts";
import { buildPlaygroundSession } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";
import identity from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

const admission = { maxBytes: 2_097_152, maxRows: 512, maxEdges: 4096, maxWork: 65_536, deadlineMs: 30_000, now: () => 0, cancelled: () => false, progress: () => {} };
const compose = (session: unknown) => preparedLocalSiteCatalogV1(fixture.entries, fixture.playgrounds, session, identity, fixture.base, admission);
test("Raster projects the exact held local editor session", () => {
  const built = buildPlaygroundSession(identity.variant, { entries: fixture.entries, playgrounds: fixture.playgrounds } as never);
  expect(built).toEqual(fixture.session);
  const rows = compose(built);
  expect(rows.targets.map(row => row.moduleUrl)).toEqual([fixture.expectedModule]);
  expect(rows.playgrounds.map(row => row.app)).toEqual([fixture.app]);
  const schema = { type: "object", required: ["version", "targets", "hosts", "playgrounds"], properties: { version: { const: 1 }, targets: { type: "array", minItems: 1, maxItems: 1 }, hosts: { type: "array", maxItems: 0 }, playgrounds: { type: "array", minItems: 1, maxItems: 1 } }, additionalProperties: false };
  expect(new Ajv({ strict: true }).validate(schema, rows)).toBe(true);
});

test("Raster refuses hosted sessions and a substitute module URL", () => {
  expect(() => compose({ ...fixture.session, hostMode: true })).toThrow();
  expect(() => compose({ ...fixture.session, plugins: [{ ...fixture.session.plugins[0], moduleUrl: "/unverified.js" }] })).toThrow();
});
