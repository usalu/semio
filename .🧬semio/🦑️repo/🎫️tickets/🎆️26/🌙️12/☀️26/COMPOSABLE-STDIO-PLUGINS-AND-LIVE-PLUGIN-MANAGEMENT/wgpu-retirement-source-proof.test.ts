import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import ts from "typescript";
import { ManualPluginSuppression } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/manual-suppression.ts";
import { retirePluginSelection } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload.ts";
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-retirement-source.cases.json" with { type: "json" };

test("a local group retirement preserves the exact source of each withdrawn actor", async () => {
  using db = new Database(":memory:");
  const oracle = db.query(`SELECT json_extract(value, '$.id') AS id,
      json_extract(value, '$.authority') AS authority FROM json_each(?1)
    UNION ALL SELECT value, NULL FROM json_each(?2)`);
  const expected = oracle.all(JSON.stringify(cases.residents), JSON.stringify(cases.absent)) as { id: string; authority: string | null }[];
  const owners = cases.residents.map(row => ({ ...row, async dispose() {} }));
  const current = new Map(owners.map(owner => [owner.id, owner]));
  const policy = new ManualPluginSuppression();
  const observed: { id: string; authority: string | null }[] = [];
  const disposals: (() => Promise<void>)[] = [];
  const worker = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts").text();
  const tree = ts.createSourceFile("frame-worker.ts", worker, ts.ScriptTarget.Latest, true);
  const definition = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "recordPluginRetirement");
  expect(definition).toBeDefined();
  const admitted = new Map(cases.admitted.map(row => [row.id, { hubAuthority: row.authority }]));
  const invalidated: string[] = [];
  const definitionJs = ts.transpileModule(definition!.getText(tree), { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  const record = new Function("manualPluginSuppression", "admittedPluginModules", "onDemandActivator",
    definitionJs + ";return recordPluginRetirement;")(policy, admitted, { invalidate: (id: string) => invalidated.push(id) });
  const suppress = (id: string, owner?: typeof owners[number]) => {
    observed.push({ id, authority: owner?.authority ?? null });
    record(id, owner?.authority ?? undefined);
  };
  const retired = retirePluginSelection(owners.map(owner => owner.id), cases.absent, {
    owner: id => current.get(id),
    known: id => cases.absent.includes(id),
    pending: () => false,
    check: () => undefined,
    reserve: () => ({ release() {}, retire: dispose => { disposals.push(dispose); } }),
    publish: batch => expect(batch).toEqual(owners),
    withdraw: (id, owner) => { expect(current.get(id)).toBe(owner); current.delete(id); },
    suppress,
  });
  expect(retired).toEqual([...owners.map(owner => owner.id), ...cases.absent]);
  expect(observed).toEqual(expected);
  for (const owner of owners) {
    expect(policy.contains(owner.id)).toBe(owner.authority === null);
    expect(policy.suppressedFromHub(owner.authority, owner.id)).toBe(owner.authority !== null);
    expect(policy.suppressedFromHub(cases.otherAuthority, owner.id)).toBe(false);
  }
  expect(policy.contains(cases.absent[0]!)).toBe(true);
  expect(invalidated).toEqual(cases.invalidated);
  expect(current.size).toBe(0);
  expect(disposals).toHaveLength(owners.length);
  expect(worker).toContain("suppress: (id, owner) => recordPluginRetirement(id, owner && hubPluginOwnerAuthority.get(owner))");
});
