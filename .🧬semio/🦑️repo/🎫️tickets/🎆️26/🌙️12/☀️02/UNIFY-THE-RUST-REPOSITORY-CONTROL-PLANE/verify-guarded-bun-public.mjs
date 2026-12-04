import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";

const [candidate, root] = process.argv.slice(2);
const fixture = "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🎯️affected/🧪️tests/🟦️.ts";
for (const [pattern, expected] of [["a leaf module selects", 0], ["no such affected test case", 1]]) {
  const args = ["test", "--smol", fixture, "-t", pattern];
  const options = { cwd: root, encoding: "utf8", timeout: 30000 };
  const oracle = spawnSync(process.execPath, args, options);
  const run = spawnSync(candidate, ["--lang=en", "tools", "exec", "--light", "bun", "--", ...args], {
    ...options, env: { ...process.env, SEMIO_REPO_PROFILE: "1" }
  });
  if (oracle.error) throw oracle.error;
  if (run.error) throw run.error;
  assert.equal(oracle.status, expected, oracle.stderr);
  assert.equal(run.status, oracle.status, run.stderr);
  const normalize = output => output.split("#repo-profile")[0].trim().replace(/\[[\d.]+(?:ms|s)\]/g, "[elapsed]");
  assert.equal(normalize(run.stdout), normalize(oracle.stdout));
  assert.equal(normalize(run.stderr), normalize(oracle.stderr));
  assert.match(run.stderr, /\ttools\.bun-test\.guarded\t/);
  if (expected === 0) assert.match(run.stderr, /1 pass\b/);
}
console.log("Public guarded Bun route preserved test selection and exit status");
