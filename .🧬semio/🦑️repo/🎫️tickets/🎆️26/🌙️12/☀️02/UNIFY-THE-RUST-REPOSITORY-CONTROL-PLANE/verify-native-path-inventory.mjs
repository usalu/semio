import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const fixture = JSON.parse(readFileSync(process.argv[2], "utf8"));
const decoder = new TextDecoder("utf-8", { fatal: true });
const paths = fixture.filePathsHex.flatMap(hex => {
  try { return [decoder.decode(Buffer.from(hex, "hex"))]; }
  catch (error) {
    if (!(error instanceof TypeError)) throw error;
    return [];
  }
});
for (const { scope, files } of fixture.queries) {
  const selected = paths.filter(path => scope === "" || path === scope || path.startsWith(scope + "/"));
  assert.deepEqual(selected.sort(), files);
}
console.log(JSON.stringify({ nativeNames: fixture.filePathsHex.length, scopes: fixture.queries.length }));
