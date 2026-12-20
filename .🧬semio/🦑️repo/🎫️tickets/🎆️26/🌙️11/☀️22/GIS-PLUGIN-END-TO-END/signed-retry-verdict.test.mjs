import assert from "node:assert/strict";
import { test } from "node:test";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const library = fileURLToPath(new URL("./signed-retry-lib.sh", import.meta.url));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const run = (fn, ...args) => spawnSync("bash", ["-c", 'source "$1"; shift; "$@"', "test", library, fn, ...args], { encoding: "utf8" });

test("an attempt passes only with its own signed acceptance marker and successful exit", () => {
  const scope = mkdtempSync(join(generated, "signed-verdict-"));
  try {
    const supervisor = join(scope, "retained-signed-exact.test");
    const hub = join(scope, "supervisor-1-2-hub.log");
    const peerHub = join(scope, "supervisor-3-4-hub.log");
    writeFileSync(hub, "dependency input unavailable\n");
    writeFileSync(peerHub, "error[E0080]: a different supervisor failed\n");
    const cases = [
      { status: 0, lines: "[supervisor] Hub ready\n", result: "failed" },
      { status: 0, lines: "[supervisor] signed acceptance passed\n", result: "passed" },
      { status: 130, lines: "[supervisor] signed acceptance passed\n", result: "cancelled" },
      { status: 1, lines: "[supervisor] Hub ready\n[supervisor] Acceptance shell-archives failed: 1\n", result: "failed" },
      { status: 1, lines: "[supervisor] signed acceptance passed\n", result: "failed" },
      { status: 75, lines: "[supervisor] Hub log " + hub + "\n", result: "retry" },
      { status: 1, lines: "[supervisor] Hub log " + peerHub + "\n", result: "compile-failed" },
      { status: 1, lines: "[supervisor] Hub log " + join(scope, "..", "supervisor-3-4-hub.log") + "\n", result: "retry" },
    ];
    for (const { status, lines, result } of cases) {
      writeFileSync(supervisor, lines);
      const verdict = run("signed_retry_disposition", String(status), supervisor, scope);
      assert.equal(verdict.status, 0, verdict.stderr);
      assert.equal(verdict.stdout.trim(), result);
    }
    const owned = run("signed_attempt_supervisor_log", "supervisor-log " + supervisor + "\n", scope);
    assert.equal(owned.stdout.trim(), supervisor);
    const ambiguous = run("signed_attempt_supervisor_log", "supervisor-log " + supervisor + "\nsupervisor-log " + supervisor + "\n", scope);
    assert.notEqual(ambiguous.status, 0);
  } finally {
    rmSync(scope, { recursive: true, force: true });
  }
});

test("relaunch and detached resume preserve the owned browser supervisor exit", () => {
  const script = fileURLToPath(new URL("./relaunch-signed-hub.sh", import.meta.url));
  const resume = fileURLToPath(new URL("./resume-signed-loop.sh", import.meta.url));
  const loop = fileURLToPath(new URL("./relaunch-signed-loop.sh", import.meta.url));
  const mock = [
    'repo() {',
    '  case " $* " in',
    '    *"capture-hub-source-cut.mjs"*)',
    "      printf '%s\\n' '{\"kind\":\"hub-signed-cut-held\",\"digest\":\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"}'",
    "      trap 'exit 0' TERM",
    '      while :; do command sleep 0.05; done;;',
    '    *" --light bun "*)',
    "      printf '%s\\n' '[supervisor] Hub ready'",
    '      if [ "$SIGNED_TEST_STATUS" -eq 0 ]; then',
    "        printf '%s\\n' '[supervisor] signed acceptance passed'",
    '      else',
    "        printf '%s\\n' '[supervisor] Acceptance shell-archives failed: 42'",
    '      fi',
    '      return "$SIGNED_TEST_STATUS";;',
    '    *) return 99;;',
    '  esac',
    '}',
    'sleep() { command sleep 0.02; }',
    'find() { return 0; }',
    'export -f repo sleep find',
    'unset REUSE_DIGEST',
    'exec bash "$1"',
  ].join("\n");
  for (const [launcher, status] of [[script, 0], [script, 42], [loop, 0], [loop, 42]]) {
    const result = spawnSync("bash", ["-c", mock, "test", launcher], {
      encoding: "utf8", timeout: 5000, env: { ...process.env, SIGNED_TEST_STATUS: String(status) },
    });
    const output = result.stdout ?? "";
    const supervisor = output.match(/^supervisor-log (.+)$/m)?.[1];
    const capture = output.match(/^capture-log (.+)$/m)?.[1];
    const retry = output.match(/^retry-log (.+)$/m)?.[1];
    try {
      assert.equal(result.status, status, result.error?.message ?? result.stderr);
      assert(!output.includes("tooling failure"), "Do not retry a completed browser verdict");
      assert(supervisor);
      assert.equal(readFileSync(supervisor + ".status", "utf8").trim(), String(status));
      const resumed = spawnSync("bash", [resume, supervisor], { encoding: "utf8", timeout: 1000 });
      assert.equal(resumed.status, status, resumed.error?.message ?? resumed.stderr);
    } finally {
      if (capture) rmSync(capture, { force: true });
      if (retry) rmSync(retry, { force: true });
      if (supervisor) {
        for (const suffix of ["", ".digest", ".pid", ".status", ".status.tmp"]) rmSync(supervisor + suffix, { force: true });
      }
    }
  }
});
