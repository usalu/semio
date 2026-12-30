const assert = require("node:assert/strict");
const fs = require("node:fs");
const { spawnSync } = require("node:child_process");
const path = require("node:path");
const test = require("node:test");
const { DatabaseSync } = require("node:sqlite");
const { candidateBuildRun } = require("./candidate-build-run.cjs");

const id = "20261228T045132880Z-72645-tvx77f";
const plan = "repo tools exec --light node -- " + path.relative(process.cwd(), path.join(__dirname, "wait-release-memory.cjs")) + " rel41 out41 --poc-lean";
const rows = [
  { state: "running", code: null, route: true, header: true, record: true, output: null },
  { state: "failed", code: 1, route: true, header: true, record: true, output: 1 },
  { state: "failed", code: 2, route: true, header: true, record: true, output: 2 },
  { state: "finished", code: 0, route: true, header: true, record: true, output: 0 },
  { state: "finished", code: 1, route: true, header: true, record: true, output: null },
  { state: "failed", code: 0, route: true, header: true, record: true, output: null },
  { state: "queued", code: 1, route: true, header: true, record: true, output: null },
  { state: "failed", code: 2, route: false, header: true, record: true, output: null },
  { state: "failed", code: 2, route: true, header: false, record: true, output: null },
  { state: "failed", code: 2, route: true, header: true, record: false, output: null },
];
const db = new DatabaseSync(":memory:");
const terminal = db.prepare("SELECT CASE WHEN $route AND $header AND $record AND (($state = 'finished' AND $code = 0) OR ($state = 'failed' AND $code != 0)) THEN $code ELSE NULL END AS code");
for (const [index, row] of rows.entries()) {
  test("candidate run " + index, () => {
    const expected = terminal.get({ route: Number(row.route), header: Number(row.header), record: Number(row.record), state: row.state, code: row.code }).code;
    assert.equal(expected, row.output);
    const dir = fs.mkdtempSync(path.join(__dirname, "🗑️generated", "candidate-run-"));
    try {
      const area = path.join(dir, "host", "f", "runs", id);
      fs.mkdirSync(area, { recursive: true });
      const log = path.join(dir, "rel41-run.log");
      const run = path.join(area, "run.json");
      fs.writeFileSync(log, row.header ? "Run " + id + ": output and log are kept on this machine\n" : "Run ../wrong: nope\n");
      fs.writeFileSync(run, "{");
      const observe = candidateBuildRun({ stateDirectory: path.join(dir, "host"), log, release: "rel41", site: "out41" });
      assert.equal(observe(), null);
      fs.unlinkSync(log);
      if (row.record) {
        fs.writeFileSync(run, JSON.stringify({
          id, version: 1, state: row.state,
          command: row.route ? plan : plan.replace("rel41 out41", "rel41 out40"),
          ...(row.code === null ? {} : { finishedAtMs: 1798433494000, exitCode: row.code }),
        }));
      }
      const result = observe();
      assert.equal(result?.exitCode ?? null, expected);
      if (expected !== null || row.state === "running") assert.deepEqual(result, { id, exitCode: expected });
      else assert.equal(result, null);
    } finally { fs.rmSync(dir, { recursive: true, force: true }); }
  });
}

test("an unrelated launcher cannot bind a candidate", () => {
  const dir = fs.mkdtempSync(path.join(__dirname, "🗑️generated", "candidate-run-"));
  try {
    const area = path.join(dir, "f", "runs", id);
    fs.mkdirSync(area, { recursive: true });
    const log = path.join(dir, "rel41-run.log");
    fs.writeFileSync(log, "Run " + id + ": output and log are kept on this machine\n");
    fs.writeFileSync(path.join(area, "run.json"), JSON.stringify({
      id, version: 1, command: "repo tools exec --light node -- /another/wait-release-memory.cjs rel41 out41 --poc-lean",
      state: "failed", finishedAtMs: 1798433494000, exitCode: 1,
    }));
    assert.equal(candidateBuildRun({ stateDirectory: dir, log, release: "rel41", site: "out41" })(), null);
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});

test("a failed repository run closes the watcher before starting browser jobs", () => {
  const generated = path.join(__dirname, "🗑️generated");
  const release = "watch" + process.pid;
  const site = release + "out";
  const log = path.join(generated, release + "-run.log");
  const stateDirectory = fs.mkdtempSync(path.join(generated, "candidate-run-"));
  try {
    const area = path.join(stateDirectory, "f", "runs", id);
    fs.mkdirSync(area, { recursive: true });
    fs.writeFileSync(log, "Run " + id + ": output and log are kept on this machine\n", { flag: "wx" });
    fs.writeFileSync(path.join(area, "run.json"), JSON.stringify({
      id, version: 1, command: plan.replace("rel41 out41 --poc-lean", release + " " + site),
      state: "failed", finishedAtMs: 1798433494000, exitCode: 17,
    }));
    const result = spawnSync(process.execPath, [path.join(__dirname, "wait-static-candidate.cjs"), release, site, release], {
      encoding: "utf8", timeout: 3000, env: { ...process.env, SEMIO_MACHINE_STATE_DIRECTORY: stateDirectory },
    });
    assert.equal(result.status, 1);
    assert.equal(result.stderr.trim(), "Candidate build " + id + " exited with code 17 before its static seal was verified");
    assert.deepEqual(fs.readdirSync(generated).filter(name => name.startsWith(release + "-")), [path.basename(log)]);
  } finally {
    fs.rmSync(log, { force: true });
    fs.rmSync(stateDirectory, { recursive: true, force: true });
  }
});
