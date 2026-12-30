import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import Ajv from "ajv";
const [fixturePath, schemaPath, sourcePath] = process.argv.slice(2);
const fixture = await Bun.file(fixturePath!).json();
const schema = await Bun.file(schemaPath!).json();
const validate = new Ajv({ strictSchema: false }).compile(schema);
const identity = createHash("sha256").update("semio/hub/native-roster/v1\0").update(Buffer.alloc(8)).digest("hex");
assert.equal(fixture.emptyIdentity, identity);
for (const row of fixture.cases) {
  const shape = validate({ schema: "semio.hub.space-native-roster/v1", spaceId: row.replySpace, roster: { identity, packages: [] } });
  assert(shape, row.name);
  if (!row.requests) continue;
  const path = new URL("/spaces/" + encodeURIComponent(row.space) + "/native-roster", "https://hub.example").pathname;
  assert.equal(path, row.path, row.name);
}
const source = await Bun.file(sourcePath!).text();
assert.match(source, /valid_native_roster_space_id[\s\S]*?credential[\s\S]*?\.http\(ctx, HttpMethod::Get,[\s\S]*?SPACE_NATIVE_PLUGIN_ROSTER_MAX_BYTES[\s\S]*?SpaceNativePluginRosterV1::decode[\s\S]*?result\.space_id != space_id/u);
console.log("Native client route, empty roster framing and schema agree across", fixture.cases.length, "cases");
