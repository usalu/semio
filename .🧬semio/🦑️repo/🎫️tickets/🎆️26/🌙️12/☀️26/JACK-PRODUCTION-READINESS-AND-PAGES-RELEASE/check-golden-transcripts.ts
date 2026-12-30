import assert from "node:assert/strict";
import { verifySingleRustTest } from "./native-test-report.ts";
const prefix = "hoisted_snapshot_10::populated_public_owner::sqlite_snapshot_jack_populated_";
const filters = [prefix + "actual_app_public_both_forms", prefix + "public_independent_edit_retirement"];
for (const filter of filters) {
  const transcript = `running 1 test\ntest ${filter} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 42 filtered out; finished in 0.01s\n`;
  verifySingleRustTest(transcript, filter);
  assert.throws(() => verifySingleRustTest(transcript.replace(" ... ok", " ... FAILED"), filter));
  assert.throws(() => verifySingleRustTest(transcript.replace(filter, filters.find(x => x !== filter)!), filter));
  assert.throws(() => verifySingleRustTest(transcript.replace("running 1 test", "running 0 tests"), filter));
}
console.log("Both exact transcript gates accept one pass and reject wrong, failed, and missing tests.");
