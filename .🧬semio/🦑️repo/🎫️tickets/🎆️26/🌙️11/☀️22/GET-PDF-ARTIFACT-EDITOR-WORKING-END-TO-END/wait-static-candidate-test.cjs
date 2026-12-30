const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const { join } = require("node:path");
const test = require("node:test");

const watcher = join(__dirname, "wait-static-candidate.cjs");
const generated = join(__dirname, "🗑️generated");
const plan = (...args) => spawnSync(process.execPath, [watcher, ...args, "--plan"], { encoding: "utf8", timeout: 3000 });

test("the actual watcher plans exact sealed jobs and keeps the release dependency order", () => {
  const result = plan("sample", "frozen", "case");
  assert.equal(result.status, 0, result.stderr);
  const output = JSON.parse(result.stdout);
  assert.equal(output.log, join(generated, "sample-run.log"));
  assert.equal(output.sitePath, join(generated, "frozen"));
  assert.deepEqual(Object.fromEntries(output.jobs.map(({ name, after }) => [name, after])), {
    boot: [], lg: [], save: [], exp: ["lg", "save"], sess: ["lg", "save"],
    forms: ["exp"], ext: ["exp"], files: ["exp"], pages: ["exp"], safety: ["sess"], repeat: ["sess", "forms", "ext"],
  });
  for (const { name, args } of output.jobs) {
    const argument = key => args.includes(key) ? args[args.indexOf(key) + 1] : undefined;
    assert.equal(argument("--run"), "case-" + name);
    assert.equal(argument("--site"), output.sitePath);
    assert.equal(argument("--site-seal"), join(generated, "sample-site-seal.json"));
    assert.equal(argument("--core-proof"), name === "repeat" ? join(generated, "sample-coreproof.json") : undefined);
  }
});

test("the watcher refuses non-local release, site and output identities", () => {
  for (const args of [["../sample", "frozen", "case"], ["sample", "../frozen", "case"], ["sample", "frozen", "../case"]]) {
    const result = plan(...args);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /Usage: wait-static-candidate\.cjs/u);
  }
});
