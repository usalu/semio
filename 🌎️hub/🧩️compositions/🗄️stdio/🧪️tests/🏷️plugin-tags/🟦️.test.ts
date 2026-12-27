import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const root = resolve(import.meta.dir, "../..");
const repo = resolve(root, "../../..");
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));

test("stdio owners have stable tags and exclusive audio, video, spreadsheet and document apps", () => {
  const fixture = read(resolve(import.meta.dir, "🔣️.json"));
  const roster = read(resolve(root, "🧩️composition/🔣️.json"));
  const schema = read(resolve(root, "🧩️composition/🧬️schema/🔣️.json"));
  expect(new Ajv().validate(schema, roster)).toBe(true);
  for (const owner of roster.owners) expect(owner.tags).toContain("stdio");
  for (const [id, tags] of Object.entries(fixture.tags)) expect(roster.owners.find((owner: any) => owner.id === id)?.tags).toEqual(tags);
  for (const [artifact, owner] of Object.entries(fixture.owners)) {
    const contribution = read(resolve(repo, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts", artifact, "🧩️composition/🔣️.json"));
    expect(new Set(contribution.apps.map((app: any) => app.owner))).toEqual(new Set([owner]));
    expect(new Set(contribution.playgrounds.map((playground: any) => playground.owner))).toEqual(new Set([owner]));
  }
});
