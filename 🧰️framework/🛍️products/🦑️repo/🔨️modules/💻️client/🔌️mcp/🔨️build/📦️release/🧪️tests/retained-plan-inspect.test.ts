import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { loadProductFunctionsV1 } from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import cases from "./retained-plan-inspect.json" with { type: "json" };

for (const row of cases) test(row.name, async () => {
  using oracle = new Database(":memory:");
  const expected = oracle.query("select case when ?1=0 or ?2='foreign' then 'store' when ?3=0 then 'plan' else 'accepted' end outcome").get(Number(row.retained), row.store, Number(row.current)) as { outcome: string };
  expect(row.outcome).toBe(expected.outcome);

  const workspace = "/workspace", root = "/held", manifest = "cli/Cargo.toml";
  const invocation = {}, control = {}, operation = {}, store = {}, releaseSourceCut = {}, network = {};
  const facts = Object.freeze({ mode: "release", root });
  const execution = { manifest: join(root, manifest), buildDirectory: "/store/lane" };
  const events: string[] = [];
  const { inspectFrozenRepoReleasePlanV1 } = await loadProductFunctionsV1(new URL("../🟦️.ts", import.meta.url), ["inspectFrozenRepoReleasePlanV1"], {
    join,
    frozenRepoReleaseCargoSelectionV1: () => ({ manifest, arguments: ["--locked"] }),
    withExistingRetainedRepositoryCompilerStoreV1: async (actualWorkspace: string, mode: string, original: unknown, parent: unknown, body: Function) => {
      expect([actualWorkspace, mode, original, parent]).toEqual([workspace, "release", invocation, control]);
      events.push("store");
      if (!row.retained) throw Error("store");
      return body(store, operation);
    },
    withFrozenReleaseSourceLaneV1: async (actualWorkspace: string, cut: {root: string}, original: unknown, actual: unknown, body: Function) => {
      expect([actualWorkspace, cut.root, original, actual]).toEqual([workspace, root, invocation, operation]);
      events.push("cut");
      return body(releaseSourceCut);
    },
    repositoryCargoNetworkV1: () => network,
    withRepositoryCargoArtifactPlanV1: async (actualManifest: string, args: string[], actualWorkspace: string, options: Record<string, unknown>, purpose: string, body: Function) => {
      expect([actualManifest, args, actualWorkspace, purpose]).toEqual([execution.manifest, ["--locked"], workspace, "inspect"]);
      expect(options).toMatchObject({ producer: "artifact", sourceRoot: root, releaseSourceCut, invocation, control: operation, network });
      events.push("inspect");
      return body({
        facts, identity: "plan", execution,
        recheck: async () => { events.push("recheck"); if (!row.current) throw Error("plan"); },
        produce: () => { throw Error("Inspection tried to produce"); },
      });
    },
  });
  const requested = row.store === "absent" ? {} : { store: row.store === "matching" ? store : {} };
  const outcome = inspectFrozenRepoReleasePlanV1({ workspace, invocation, control, ...requested, replay: { root, digest: "source" } });
  if (row.outcome === "accepted") {
    const result = await outcome;
    expect(result).toEqual({ facts, identity: "plan", execution });
    expect(Object.isFrozen(result)).toBe(true);
    expect(Object.isFrozen(result.execution)).toBe(true);
  } else {
    await expect(outcome).rejects.toThrow(row.outcome);
  }
  expect(events).toEqual(row.outcome === "store" ? ["store"] : ["store", "cut", "inspect", "recheck"]);
});
