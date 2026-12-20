import { expect, test } from "bun:test";
import Ajv from "ajv";
import { rootDevPlaygroundFreshCapabilitiesV1 } from "../🟦️.ts";
import { prepareRootPlaygroundBirthV1, rootCommandFreshCapabilitiesV1 } from "../../../🌱️birth/🟦️.ts";
import type { NativeBuildCallerCapabilitiesV1 } from "../../../../🏗️build/📥️caller/📋️contract/🟦️.ts";
import authoringSchema from "../../../../🏗️build/🧬️schema/📥️authoring.json" with { type: "json" };
import fixture from "./playground-budget.json" with { type: "json" };

test("the retained PDF playground uses the authored bound for its exact request", async () => {
  const root = process.cwd();
  const original = await rootDevPlaygroundFreshCapabilitiesV1(root, fixture.argv, {}) as unknown as NativeBuildCallerCapabilitiesV1;
  expect(original.native.child.maximumElapsedMilliseconds).toBe(14400000);
  const issue = (value: unknown) => rootCommandFreshCapabilitiesV1(root, fixture.argv, { SEMIO_SCRIPT_CAPABILITIES: JSON.stringify(value) });
  const validate = new Ajv({ strict: true }).compile(authoringSchema);
  for (const { milliseconds, accepted } of fixture.childLimits) {
    const native = { ...original.native, child: { ...original.native.child, maximumElapsedMilliseconds: milliseconds } };
    const candidate = { ...original, native, launches: [original.arguments] };
    expect(validate(candidate)).toBe(accepted);
    if (accepted) expect(await issue(candidate)).toEqual({ ...original, native });
    else await expect(issue(candidate)).rejects.toThrow();
  }
  await expect(issue({ ...original, buildMode: "release" })).rejects.toThrow();
  await expect(issue({ ...original, codeRoot: "other" })).rejects.toThrow();
  await expect(issue({ ...original, workspaceRoot: "other" })).rejects.toThrow();
  await expect(rootCommandFreshCapabilitiesV1(root, fixture.argv, { SEMIO_SCRIPT_CAPABILITIES: "{" })).rejects.toThrow();
  await expect(issue({ ...original, arguments: original.arguments.slice(0, -1) })).rejects.toThrow();
  await expect(issue({ ...original, selection: original.selection.slice(0, -1) })).rejects.toThrow();
  await expect(issue({ ...original, tool: "other" })).rejects.toThrow();
});

test("received playground invocation never remints ambient capabilities", async () => {
  let called = false;
  const received = { SEMIO_SCRIPT_PROCESS_INVOCATION: "issued", SEMIO_SCRIPT_CAPABILITIES: "{" };
  expect(await prepareRootPlaygroundBirthV1(fixture.argv, received, async () => { called = true; return {}; })).toBeUndefined();
  expect(called).toBe(false);
});
