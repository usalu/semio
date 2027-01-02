import assert from "node:assert/strict";
import { resolve } from "node:path";
const { stagedTextPrefill } = await import(resolve(process.argv[2]!));
const cases = {
  ordinary: ["first frame\n", "second frame\n"],
  large: Array.from({ length: 64 }, () => "Grüße\n".repeat(1300)),
  limit: ["x".repeat(1048572)],
};
for (const [name, fragments] of Object.entries(cases)) {
  const expected = fragments.join("");
  assert.equal(stagedTextPrefill(fragments), expected);
  const elapsed = [];
  for (let i = 0; i < 9; i++) {
    const start = performance.now();
    const text = stagedTextPrefill(fragments);
    elapsed.push(performance.now() - start);
    assert.equal(text, expected);
  }
  elapsed.sort((a, b) => a - b);
  console.log(name, elapsed[4]!.toFixed(3));
}
