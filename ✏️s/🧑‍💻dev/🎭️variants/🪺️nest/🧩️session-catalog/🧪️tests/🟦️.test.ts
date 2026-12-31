import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import { preparedNestCatalogV1 } from "../🟦️.ts";
import { buildPlaygroundSession } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";

const admission = () => ({ maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: Date.now() + 30000, now: () => Date.now(), cancelled: () => false, progress: () => {} });
const schema = { type: "object", required: ["version", "targets", "hosts", "playgrounds"], properties: { version: { const: 1 }, targets: { type: "array", minItems: 1, maxItems: 1 }, hosts: { type: "array", maxItems: 0 }, playgrounds: { type: "array", minItems: 1, maxItems: 1 } }, additionalProperties: false };
for (const variant of ["nest2d", "nest3d"]) {
  const session = buildPlaygroundSession(variant, { entries: fixture.entries, playgrounds: fixture.playgrounds } as never);
  const run = (entries: unknown = fixture.entries, playgrounds: unknown = fixture.playgrounds, input: unknown = session) => preparedNestCatalogV1(entries, playgrounds, input, variant, fixture.base, admission());
  test(`${variant} admits the actual session producer and selected app`, () => {
    const rows = run();
    expect(rows.targets.map(row => row.pluginId)).toEqual(["nest"]);
    expect(rows.targets[0]!.moduleUrl).toBe(fixture.expectedModule);
    expect(rows.playgrounds[0]!.app).toBe(`s.nest.${variant}@1/*#editor`);
    expect(new Ajv({ strict: true }).validate(schema, rows)).toBe(true);
  });
  test(`${variant} refuses changed session ownership and routes`, () => {
    expect(() => run(fixture.entries, fixture.playgrounds, { ...session, variant: "other" })).toThrow();
    expect(() => run(fixture.entries, fixture.playgrounds, { ...session, hostMode: true })).toThrow();
    expect(() => run(fixture.entries, fixture.playgrounds, { ...session, defaultAppId: "wrong" })).toThrow();
    expect(() => run(fixture.entries, fixture.playgrounds, { ...session, plugins: [{ ...session.plugins[0], moduleUrl: "https://evil.test/bridge.js" }] })).toThrow();
    expect(() => run([{ ...fixture.entries[0], dependsOn: ["missing"] }])).toThrow();
    expect(() => run([...fixture.entries, { ...fixture.entries[0], pluginId: "other" }])).toThrow();
    expect(() => run(fixture.entries, [], session)).toThrow();
  });
}
