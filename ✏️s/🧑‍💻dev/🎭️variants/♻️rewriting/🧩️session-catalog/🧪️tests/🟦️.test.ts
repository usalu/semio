import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import { preparedLocalSiteCatalogV1 } from "../../../../🧩️catalog/🧭️session/🟦️.ts";
import { buildPlaygroundSession } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";

import identity from "../🧬️schema/🔣️.json" with { type: "json" };

const admission = () => ({ maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: Date.now() + 30000, now: () => Date.now(), cancelled: () => false, progress: () => {} });
const run = (entries: unknown = fixture.entries, playgrounds: unknown = fixture.playgrounds, session: unknown = fixture.session) => preparedLocalSiteCatalogV1(entries, playgrounds, session, identity, fixture.base, admission());

test("the prepared Rewriting session supplies the exact local catalog and group tags", () => {
  const rows = run();
  expect(rows.targets.map(row => row.pluginId)).toEqual(["trinity"]);
  expect(rows.targets[0]!.tags).toEqual([]);
  expect(rows.targets[0]!.moduleUrl).toBe(fixture.expectedModule);
  expect(rows.playgrounds[0]!.app).toBe(fixture.app);
  const schema = { type: "object", required: ["version", "targets", "hosts", "playgrounds"], properties: { version: { const: 1 }, targets: { type: "array", minItems: 1 }, hosts: { type: "array", maxItems: 0 }, playgrounds: { type: "array", minItems: 1, maxItems: 1 } }, additionalProperties: false };
  expect(new Ajv({ strict: true }).validate(schema, rows)).toBe(true);
});

test("the actual session producer agrees with the neutral Rewriting fixture", () => {
  const session = buildPlaygroundSession(fixture.variant, { entries: fixture.entries, playgrounds: fixture.playgrounds } as never);
  expect(session).toEqual(fixture.session);
  expect(run(fixture.entries, fixture.playgrounds, session).targets[0]!.moduleUrl).toBe(fixture.expectedModule);
});

test("unrelated, substituted, incomplete and hosted sessions are refused", () => {
  expect(() => run(fixture.entries, fixture.playgrounds, { ...fixture.session, variant: "s" })).toThrow();
  expect(() => run(fixture.entries, fixture.playgrounds, { ...fixture.session, hostMode: true })).toThrow();
  expect(() => run(fixture.entries, fixture.playgrounds, { ...fixture.session, defaultAppId: "wrong" })).toThrow();
  expect(() => run(fixture.entries, fixture.playgrounds, { ...fixture.session, plugins: [{ ...fixture.session.plugins[0], moduleUrl: "https://evil.test/bridge.js" }] })).toThrow();
  expect(() => run([{ ...fixture.entries[0], dependsOn: ["missing"] }])).toThrow();
  expect(() => run([...fixture.entries, { ...fixture.entries[0], pluginId: "other" }])).toThrow();
  expect(() => run(fixture.entries, [], fixture.session)).toThrow();
});
