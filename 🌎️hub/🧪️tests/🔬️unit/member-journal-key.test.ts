import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import fixture from "../🧫️fixtures/🚧️hub-boundaries/member-journal.json";
import schema from "../../🏗️bootstrap/👥️presence/🧬️schema/member-journal.json";

test("member journal vectors use exact length-framed scope and SHA-256", () => {
  expect(schema.inputFields).toEqual(["space", "parent", "owner", "slot", "childId", "artifactId"]);
  const keys = new Set<string>();
  for (const row of fixture.cases) {
    const hash = createHash("sha256");
    for (const field of schema.inputFields) {
      const bytes = Buffer.from(row[field as keyof typeof row], "utf8");
      const length = Buffer.alloc(8);
      length.writeBigUInt64BE(BigInt(bytes.length));
      hash.update(length).update(bytes);
    }
    const key = schema.domain + hash.digest("hex");
    expect(key).toBe(row.key);
    expect(keys.has(key)).toBe(false);
    keys.add(key);
  }
});
