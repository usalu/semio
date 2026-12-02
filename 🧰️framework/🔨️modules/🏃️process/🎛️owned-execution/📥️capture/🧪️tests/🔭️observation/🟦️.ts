import { expect, spyOn, test } from "bun:test";
import * as childProcess from "node:child_process";
import { createRequire } from "node:module";
import { captureOwnedCommandResultV1, captureOwnedObservationV1 } from "../../🟦️.ts";
import { createScriptProcessEnvelope, withIssuedResourceControlV1, withScriptProcessEnvelope } from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import fixture from "./🔣️.json";

const probe = process.execPath + "-missing-owned-observation";
const output = { maximumBytes: 1024, maximumLines: 16 };
const independent = createRequire(import.meta.url)("cross-spawn") as {
  sync(command: string, args: string[]): { error?: NodeJS.ErrnoException };
};
const envelope = () => createScriptProcessEnvelope({ version: 1, owner: "owned-observation-fixture", maximumElapsedMilliseconds: 10_000 }, {}, Date.now());

test("an unavailable probe leaves the owner open for subsequent capture", async () => {
  expect(independent.sync(probe, []).error?.code).toBe(fixture.missingProbe.systemError);
  await withScriptProcessEnvelope(envelope(), invocation =>
    withIssuedResourceControlV1(invocation, "fixture:observation", 5000, async control => {
      expect(await captureOwnedObservationV1(probe, [], process.cwd(), { control, output })).toBe(fixture.missingProbe.observation);
      const next = await captureOwnedCommandResultV1(process.execPath, ["-e", `process.stdout.write(${JSON.stringify(fixture.missingProbe.nextOwnedOutput)})`], process.cwd(), { control, output });
      expect(next.stdout).toBe(fixture.missingProbe.nextOwnedOutput);
    }));
});

test("the same unavailable ordinary command closes its owner", async () => {
  await expect(withScriptProcessEnvelope(envelope(), invocation =>
    withIssuedResourceControlV1(invocation, "fixture:required", 5000, async control => {
      await captureOwnedCommandResultV1(probe, [], process.cwd(), { control, output }).catch(() => undefined);
    }))).rejects.toMatchObject({ code: fixture.missingProbe.systemError });
});

test("a probe whose spawn reports a bad descriptor leaves admission open", async () => {
  const { systemError, operation, observation } = fixture.descriptorFailure;
  const spawn = spyOn(childProcess, "spawn").mockImplementationOnce(() => {
    throw Object.assign(new Error(systemError), { code: systemError, syscall: `${operation} ${probe}` });
  });
  try {
    await withScriptProcessEnvelope(envelope(), invocation =>
      withIssuedResourceControlV1(invocation, "fixture:descriptor-failure", 5000, async control => {
        expect(await captureOwnedObservationV1(probe, [], process.cwd(), { control, output })).toBe(observation);
      }));
    expect(spawn).toHaveBeenCalledTimes(1);
  } finally {
    spawn.mockRestore();
  }
});
