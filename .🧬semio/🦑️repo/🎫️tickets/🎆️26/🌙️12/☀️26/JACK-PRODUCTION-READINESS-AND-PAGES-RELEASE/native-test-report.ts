import { strict as assert } from "node:assert";

/** 🧪️ Requires the selected Rust test to have run and passed exactly once. */
export function verifySingleRustTest(log: string, filter: string): void {
  const lines = log.split(/\r?\n/u);
  assert.deepEqual(lines.filter(line => /^running \d+ tests?$/u.test(line)), ["running 1 test"]);
  const selected = lines.filter(line => line.startsWith(`test ${filter} ...`));
  assert.deepEqual(selected, [`test ${filter} ... ok`], `Expected one passing execution of ${filter}`);
  const summaries = lines.filter(line => line.startsWith("test result:"));
  assert.equal(summaries.length, 1, "Expected exactly one Rust test summary");
  assert.match(summaries[0], /^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; \d+ filtered out; finished in /u);
}
