/** 🚦️ The exit status of a refused repo command passes through the native bootstrap unchanged: a graph read the fleet did not serve ends `repo run workspace:setup` with 75 (try again later), and the bootstrap, and with it the worker runner, must report 75, not a generic 1. */
import {describe, expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join, resolve} from "node:path";

const script = readFileSync(resolve(import.meta.dir, "../../🐚️.sh"), "utf8");
const body = script.slice(script.indexOf("repo_bootstrap() {"), script.indexOf("#endregion 🔖️RepoBootstrap"));
const run = (failing: string, status: number, hold = 0, word = "") => {
  const directory = mkdtempSync(join(tmpdir(), "bootstrap-status-")), stub = join(directory, "repo");
  writeFileSync(stub, `#!/bin/bash\necho "ran: $*"\nif [ "$*" = "${failing}" ]; then exit ${status}; fi\nexit 0\n`, {mode: 0o755});
  try {
    return spawnSync("/bin/bash", ["-c", `set -euo pipefail
SKIP_REPO_BOOTSTRAP=0; REPO_ROOT=/tmp; LOCAL_BIN=/tmp; BOOTSTRAP_REPO=${stub}
verified_repo() { printf %s ${stub}; }
NATIVE_HOLD=hold; NATIVE_INSTALL=install; BY_HAND=${word}
node() { echo "asked: $*"; return ${hold}; }
ensure_launcher() { :; }
heal_dangling_dependency_links() { :; }
log() { :; }
${body}
repo_bootstrap
echo reached-end`], {encoding: "utf8", env: {PATH: "/usr/bin:/bin"}});
  } finally { rmSync(directory, {recursive: true, force: true}); }
};

describe("native bootstrap status", () => {
  test("the status of the failing repo command is the status of the bootstrap", () => {
    expect(body.length).toBeGreaterThan(100);
    for (const [command, status] of [["dependencies ensure", 75], ["run workspace:setup", 75], ["dependencies sync --all", 75], ["run repo-mcp:install", 3]] as const) {
      const result = run(command, status);
      expect({command, status: result.status, end: result.stdout.includes("reached-end")}).toEqual({command, status, end: false});
    }
  });
  test("a refusing hold ends the bootstrap before any repo command starts, with or without the word", () => {
    for (const word of ["", "--install-despite-hold"]) {
      const result = run("none", 0, 1, word);
      expect({word, status: result.status, asked: result.stdout.includes(`asked: hold /tmp${word && ` ${word}`}\n`), ran: result.stdout.includes("ran:"), end: result.stdout.includes("reached-end")}).toEqual({word, status: 1, asked: true, ran: false, end: false});
    }
  });
  test("the word installs with the word and never through the held route", () => {
    const result = run("none", 0, 0, "--install-despite-hold"), ran = result.stdout.split("\n").filter(line => line.startsWith("ran: "));
    expect(result.status).toBe(0);
    expect(ran).toContain("ran: run repo-mcp:build --configuration=release");
    expect(ran).toContain("ran: install install --install-despite-hold");
    expect(ran).not.toContain("ran: run repo-mcp:install");
  });
  test("no failure reaches the end of the bootstrap", () => {
    const result = run("none", 0);
    expect({status: result.status, end: result.stdout.includes("reached-end")}).toEqual({status: 0, end: true});
  });
});
