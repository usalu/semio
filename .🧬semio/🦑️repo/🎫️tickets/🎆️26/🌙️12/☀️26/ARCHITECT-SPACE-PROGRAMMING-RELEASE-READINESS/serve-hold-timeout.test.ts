import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import Ajv from "ajv";
import { expect, test } from "bun:test";
import { ensureDevServe, parseDevServeHoldArgsV1, type DevServeWorldV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚀️local-hub/🏃️execution/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./serve-hold-timeout.json" with { type: "json" };

test("the nested serve command honors and bounds its own startup duration", async () => {
  const oracle = spawnSync("repo", ["tools", "exec", "--light", "python3", "--", fileURLToPath(new URL("./serve-hold-timeout.py", import.meta.url))], { encoding: "utf8" });
  assert.equal(oracle.status, 0, oracle.stderr);
  const reference = JSON.parse(oracle.stdout.split("\n").find(line => line.startsWith("["))!);
  const valid = new Ajv({ strict: true }).compile(schema.$defs.DevServeHoldOptionsV1);
  expect(reference).toEqual(fixture.cases.map(row => row.options));
  for (const row of fixture.cases) {
    if (row.options === null) {
      expect(() => parseDevServeHoldArgsV1(row.args)).toThrow();
      continue;
    }
    const result = parseDevServeHoldArgsV1(row.args);
    expect(result).toEqual(row.options);
    expect(valid(result)).toBe(true);
  }

  for (const row of fixture.cases.slice(0, 2)) {
    let now = 0, started = false, terminated = false;
    const world: DevServeWorldV1 = {
      answers: async () => started && now >= fixture.readyAfterMs,
      portInUse: async () => false,
      spawnServe: () => { started = true; return { pid: 5, exited: () => terminated }; },
      terminate: () => { terminated = true; },
      now: () => now,
      sleep: async ms => { now += ms; },
    };
    const pending = ensureDevServe({ repoRoot: process.cwd(), locale: "en", world, ...parseDevServeHoldArgsV1(row.args) });
    if (row.options && "bootBoundMs" in row.options) {
      const serve = await pending;
      expect(now).toBe(fixture.readyAfterMs);
      expect(terminated).toBe(false);
      await serve.stop();
    } else {
      await expect(pending).rejects.toThrow("did not answer");
      expect(now).toBe(fixture.existingBoundMs);
    }
    expect(terminated).toBe(true);
  }
});
