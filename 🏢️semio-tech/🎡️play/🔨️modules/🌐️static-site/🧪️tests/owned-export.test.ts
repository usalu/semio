import { expect, test } from "bun:test";
import Ajv from "ajv";
import project from "../../../📋️project.json" with { type: "json" };
import schema from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️orchestration/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./owned-export.json" with { type: "json" };
import { buildAndExportEnergyV1, publishHeldBundleV1 } from "../📦️owned-export.ts";
import { consumeOwnerArgumentsV1, encodeOwnerArgumentsV1 } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📤️arguments/🟨️.mjs";
import { buildOrchestrationContextV1 } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️orchestration/🟨️.mjs";

test("the owned export declares one actual release child", () => {
  const target = project.targets[fixture.target as keyof typeof project.targets] as any;
  expect(project.name).toBe(fixture.project);
  expect(target.cache).toBe(false);
  expect(target.dependsOn).toEqual([]);
  expect(target.options.env.SEMIO_BUILD_MODE).toBe("release");
  expect(target.metadata.semio.buildMode.fixed).toBe("release");
  expect(target.defaultConfiguration).toBe("release");
  expect(target.metadata.semio.execution.children).toEqual([fixture.child]);
  expect(new Ajv({ strict: false }).validate(schema, target.metadata.semio.execution)).toBe(true);
  const graph = { [fixture.project]: { targets: { [fixture.target]: target } }, [fixture.child.project]: { targets: { [fixture.child.target]: {} } } };
  const context = buildOrchestrationContextV1(graph, { project: fixture.project, target: fixture.target, configuration: "release" });
  expect(context?.targets.map((row: { project: string; target: string }) => `${row.project}:${row.target}`)).toEqual([`${fixture.project}:${fixture.target}`, `${fixture.child.project}:${fixture.child.target}`]);
});

test("literal candidate, repeated descriptors and previous site survive task transport", () => {
  for (const args of [fixture.arguments, [...fixture.arguments, fixture.preparedArgument]]) {
    const consumed = consumeOwnerArgumentsV1({ SEMIO_OWNER_ARGUMENTS: encodeOwnerArgumentsV1(args) });
    expect(consumed.arguments).toEqual(args);
    expect(consumed.environment.SEMIO_OWNER_ARGUMENTS).toBeUndefined();
  }
});

test("the declared child runs before export and refusal stops publication", async () => {
  const calls: string[] = [];
  await expect(buildAndExportEnergyV1(async target => { calls.push(target); throw Error("refused"); }, async () => { calls.push("export"); })).rejects.toThrow("refused");
  expect(calls).toEqual([`${fixture.child.project}:${fixture.child.target}`]);
  expect(await buildAndExportEnergyV1(async target => { calls.push(target); }, async () => { calls.push("export"); return 1; })).toBe(1);
  expect(calls.slice(1)).toEqual([`${fixture.child.project}:${fixture.child.target}`, "export"]);
});

test("prepared publication runs entirely under the owner's held bundle callback", async () => {
  const calls: string[] = [];
  const hold = async (consume: (path: string) => Promise<number>) => {
    calls.push("held");
    try { return await consume("owned bundle"); } finally { calls.push("released"); }
  };
  expect(await publishHeldBundleV1(hold, async path => { calls.push(path); return 1; })).toBe(1);
  expect(calls).toEqual(["held", "owned bundle", "released"]);
  await expect(publishHeldBundleV1(hold, async () => { throw Error("publish failed"); })).rejects.toThrow("publish failed");
  expect(calls.slice(-2)).toEqual(["held", "released"]);
});
