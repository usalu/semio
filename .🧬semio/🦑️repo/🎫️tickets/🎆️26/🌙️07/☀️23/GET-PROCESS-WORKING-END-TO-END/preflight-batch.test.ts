/** 🧪 Verifies authenticated batch grants and grouped shell ordering. */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { test } from "bun:test";
import { requirePreflightGrant } from "./verify-preflight-grant";

const env = { SEMIO_HOST_CAPACITY_GRANT: "grant", SEMIO_HOST_CAPACITY_PLAN: "present" };
const plan = { id: "grant", memoryMegabytes: 1024 };
const grant = { id: "grant", reservedMegabytes: 1024, cpu: 1, retainReservation: true };
const read = (file: string) => readFileSync(new URL(file, import.meta.url), "utf8");

test("requires matching, retained capacity for the batch", () => {
  requirePreflightGrant(env, plan, grant);
  for (const [environment, admitted, live] of [
    [{}, plan, grant],
    [env, undefined, grant],
    [env, plan, undefined],
    [env, { ...plan, id: "other" }, grant],
    [env, { ...plan, memoryMegabytes: 1023 }, grant],
    [env, plan, { ...grant, id: "other" }],
    [env, plan, { ...grant, reservedMegabytes: 1023 }],
    [env, plan, { ...grant, cpu: 0 }],
    [env, plan, { ...grant, retainReservation: false }],
    [{ ...env, SEMIO_HOST_CAPACITY: "off" }, plan, grant],
  ] as const) {
    assert.throws(() => requirePreflightGrant(environment, admitted, live));
  }
});

test("runs component preflights in order and stops at the first failure", () => {
  const rebuild = read("./rebuild-process-acceptance.sh");
  const batch = rebuild.slice(rebuild.indexOf("run_preflight_batch()"), rebuild.indexOf("if [[ ${1:-} == --preflight-group"));
  assert.ok(batch.startsWith("run_preflight_batch()"));
  for (const { failed, status, called } of JSON.parse(read("./preflight-batch-cases.json"))) {
    const program = `${batch}\nhub_preflight() { print -r -- $1 >&2; [[ $1 != process-extension-robotic || ${failed} != robotic ]]; }\nrun_preflight_batch process process-extension-robotic process-extension-wood`;
    const result = spawnSync("zsh", ["-c", program], { encoding: "utf8" });
    assert.equal(result.status, status);
    assert.deepEqual(result.stderr.trim().split("\n"), called);
  }
});

test("acquires one batch reservation before any build and validates inheritance", () => {
  const rebuild = read("./rebuild-process-acceptance.sh");
  const hub = read("./hub-build.sh");
  const inherited = hub.slice(hub.indexOf('if [[ "${2:-}" == --preflight-inherited ]]'), hub.indexOf('cd "$R" || exit 1'));
  assert.match(rebuild, /repo capacity run --memory=1024 --cpu=1 -- .*--preflight-group/);
  assert.ok(rebuild.indexOf('--preflight-group "${components[@]}"') < rebuild.indexOf('phase="build:$component"'));
  assert.match(hub, /repo capacity run --memory=1024 --cpu=1/);
  assert.match(inherited, /verify-preflight-grant[^\n]*\n[^\n]*hub-cargo\.sh.*preflight/);
  assert.doesNotMatch(inherited, /repo capacity run/);
});
