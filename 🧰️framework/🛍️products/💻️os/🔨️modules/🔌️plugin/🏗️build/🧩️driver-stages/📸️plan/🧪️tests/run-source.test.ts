import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { join, relative, resolve, sep } from "node:path";
import { readFileSync } from "node:fs";
import fixture from "./run-source.json" with { type: "json" };
import { runSourceComponentPlanV1 } from "../🎯️run-source.ts";
import { preparedWgpuCargoSelectionV1, runSourceWgpuCargoSelectionV1 } from "../../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧊️wgpu/📋️selection/🟦️.ts";
const { admitNativeBuildPlanV1 } = await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/📋️contract/🟦️.ts"));

test("run source admits Cargo-only renderer and preserves component plan refusal", () => {
 const db = new Database(":memory:");
 for (const row of fixture.cases) {
  const oracle = db.query("select case when ? > 0 then 'component' when ? > 0 then 'cargo' else 'refuse' end").values(row.plugins.length, row.cargo.length)[0]?.[0];
  expect(oracle).toBe(row.expected); let calls = 0;
  const run = () => runSourceComponentPlanV1(new Set(row.plugins), row.cargo, () => { calls++; return "plan"; });
  if (row.expected === "refuse") expect(run).toThrow();
  else expect(run()).toBe(row.expected === "component" ? "plan" : undefined);
  expect(calls).toBe(row.expected === "component" ? 1 : 0);
 }
 const renderer = preparedWgpuCargoSelectionV1(), selected = runSourceWgpuCargoSelectionV1(resolve("."));
 expect(selected.manifest).toBe(join(resolve("."),renderer.manifest));
 expect(selected.arguments).toEqual(renderer.packages.flatMap(name => ["--package", name]));
 expect(() => admitNativeBuildPlanV1({ version: 1, passes: [] })).toThrow("/passes");
 db.close();
});

test("the real capture route prepares only the selected renderer and scopes its lock settlement", async () => {
 const path = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts"), source = readFileSync(path, "utf8");
 const start = source.indexOf("export async function captureComponentRunSourceV1("), end = source.indexOf("\n}\n", start);
 expect(start).toBeGreaterThanOrEqual(0); expect(end).toBeGreaterThan(start);
 const code = new Bun.Transpiler({ loader: "ts" }).transformSync(source.slice(start, end + 2)).replace("export async function", "async function");
 const events: unknown[][] = [], root = resolve("."), selected = runSourceWgpuCargoSelectionV1(root), control = {}, invocation = {};
 const bindings = {
  requireIssuedResourceControlInvocationV1: () => {}, readNativeCallerAuthorityV1: () => ({ original: { buildMode: "prototype" }, sourceRoot: root }),
  sameCallerCheckoutV1: () => true, holdRunSourceV1: async (path: string) => ({ root: path, digest: "digest" }),
  buildModeEnvironment: () => ({}), runSourceComponentPlanV1,
  componentPassPlanV1: () => { throw Error("empty component plan must not be built"); },
  prepareComponentOwnersV1: () => { throw Error("no component owner may be prepared"); },
  repositoryCargoPreparationStorageV1: () => "storage",
  prepareCargoWorkspaceInvocation: async (...args: unknown[]) => { events.push(["cargo", ...args]); },
  scriptInvocationEnvironment: () => ({}), snapshotStepOwnerV1: () => ({}), relative, sep,
  componentSnapshotLockSettlementV1: (...args: unknown[]) => { events.push(["settlement", ...args]); return "settler"; },
  captureRepositoryComponentSnapshotV1: async (...args: unknown[]) => { events.push(["capture", ...args]); return "/snapshot"; },
 };
 const capture = new Function(...Object.keys(bindings), `${code}; return captureComponentRunSourceV1;`)(...Object.values(bindings));
 const result = await capture(root, { invocation, control, pluginIds: new Set(), cargo: [selected], log: () => {} });
 expect(result.root).toBe("/snapshot");
 expect(events.map(row => row[0])).toEqual(["cargo", "settlement", "capture"]);
 expect(events[0]![3]).toEqual(["build", "--manifest-path", selected.manifest, ...selected.arguments]);
 expect(events[1]![4]).toBeUndefined();
 expect(events[1]![5]).toEqual([relative(root, selected.manifest).split(sep).join("/")]);
});
