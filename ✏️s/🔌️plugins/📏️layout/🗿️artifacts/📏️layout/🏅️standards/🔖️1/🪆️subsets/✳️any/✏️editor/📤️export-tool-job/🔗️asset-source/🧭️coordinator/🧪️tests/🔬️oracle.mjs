import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8"));
for (const source of fixture.sources) assert.equal(createHash("sha256").update(source.text).digest("hex"), source.sha256);
assert.deepEqual(fixture.linkToMember, [0, 0, 1, null, null]);
console.log("Node SHA-256 verified both asset identities");
