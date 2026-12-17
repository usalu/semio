const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");

const [stage, cli, sandbox] = process.argv.slice(2);
const read = file => readFileSync(file, "utf8");
const overlay = read(join(stage, "overlay.rs"));
const initializer = source => source.match(/command::Placement\s*\{([^}]+)\}/)[1];
const fields = source => Array.from(source.matchAll(/([A-Za-z_]+):\s/g), match => match[1]);
const declared = overlay.match(/pub struct Placement[^\{]+\{([^}]+)\}/)[1];
const cliFields = fields(initializer(read(join(cli, "🏃️script-runtime", "stage_lock.rs"))));
const testFields = fields(initializer(read(join(stage, "🧪️tests", "command.rs"))));
assert.deepEqual(cliFields, fields(declared).filter(name => name !== "test_path_limit"));
assert.deepEqual(testFields, fields(declared));

const source = read(join(sandbox, "♻️reclaim", "🦀️.rs"));
assert.match(source, /pub fn reclaim\(root: &Path, home: &Path, time: u64, env: Environment<'_>\)/);
assert.match(read(join(cli, "🪪️session", "🦀️.rs")),
  /store::sandbox::reclaim\(root, &store::paths\(session\)\.0, store::now\(\), env\)/);

const vectors = JSON.parse(read(join(sandbox, "🧪️tests", "🧫️fixtures", "♻️reclaim.json")));
const { layout } = JSON.parse(read(join(sandbox, "🔣️.json")));
for (const row of vectors) {
  const maximumAge = row.pid == null ? layout.graceMilliseconds : layout.staleHeartbeatMilliseconds;
  const age = row.pid == null ? row.directoryAgeMilliseconds : row.heartbeatAgeMilliseconds;
  assert.equal((row.pid != null && !row.alive) || age > maximumAge, row.abandoned, JSON.stringify(row));
}
console.log(`Current placement and reclaim callers match their declarations and ${vectors.length} neutral sandbox cases passed`);
