import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import { normsRefreshSelectionV1 } from "../📋️plan.ts";
import { requireNormsRefreshDeclaredInputsV1 } from "../🔏️inputs/🟦️.ts";

test("refresh selects only distinct authored component IDs and exact model arguments", () => {
  const db = new Database(":memory:"), validate = new Ajv({ strict: true }).compile(schema);
  try {
    for (const row of fixture.cases) {
      const distinct = db.query("select count(*)=count(distinct json_extract(value,'$.pluginId')) and count(*)=count(distinct json_extract(value,'$.name')) n from json_each(?1)").get(JSON.stringify(row.owners)) as { n: number };
      expect(Boolean(validate(row.owners)) && Boolean(distinct.n), row.id).toBe(row.accepted);
      if (!row.accepted) { expect(() => normsRefreshSelectionV1(row.owners)).toThrow(); continue; }
      const selection = normsRefreshSelectionV1(row.owners);
      expect(selection.segments).toEqual([...row.ids, "--profile", "release", "--facet", "model", "--snapshot-sources"]);
      expect(() => selection.requirePlan(row.owners.map(owner => ({ name: owner.name, manifest: owner.manifest })))).not.toThrow();
      expect(() => selection.requirePlan([...row.owners, { name: "other", manifest: "/other" }])).toThrow();
      const staged = row.owners.map(owner => `${owner.name}:release`);
      expect(() => selection.requireOutcome({ staged: staged.toReversed(), failed: [] })).not.toThrow();
    }
  } finally { db.close(); }
});

test("refresh accepts exactly one successful release stage for each selected owner", () => {
  const owners = fixture.cases.find(row => row.id === "six")!.owners.slice(0, 2);
  const selection = normsRefreshSelectionV1(owners);
  const db = new Database(":memory:");
  try {
    const validate = db.query(`with expected(label) as (
      select json_extract(value,'$.name') || ':release' from json_each(?1)
    ), actual(label) as (select value from json_each(?2))
    select json_array_length(?3)=0 and (select count(*) from actual)=(select count(*) from expected)
      and not exists (select label from expected except select label from actual) as accepted`);
    for (const row of fixture.outcomes) {
      const oracle = validate.get(JSON.stringify(owners), JSON.stringify(row.staged), JSON.stringify(row.failed)) as { accepted: number };
      expect(Boolean(oracle.accepted), row.id).toBe(row.accepted);
      const verify = () => selection.requireOutcome(row);
      if (row.accepted) expect(verify, row.id).not.toThrow();
      else expect(verify, row.id).toThrow("incomplete");
    }
  } finally { db.close(); }
});

test("refresh holds the real compiler runtime and refuses a plan outside its authored owners", async () => {
  const { readFileSync } = await import("node:fs"), ts = await import("typescript"), { join } = await import("node:path");
  const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8"), tree = ts.createSourceFile("refresh.ts", source, ts.ScriptTarget.Latest, true);
  const node = tree.statements.find((item): item is import("typescript").FunctionDeclaration => ts.isFunctionDeclaration(item) && item.name?.text === "refreshNormsReleaseDescriptorsV1")!;
  const code = ts.transpileModule(node.getText(tree).replace(/^export /u, "") + ";return refreshNormsReleaseDescriptorsV1;", { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  const owners = fixture.cases.find(row => row.id === "six")!.owners.map(owner => ({ ...owner, manifest: `${owner.manifest}/Cargo.toml` })), events: string[] = [], invocation = {}, control = {};
  const project = JSON.parse(readFileSync(new URL("../../../📋️project.json", import.meta.url), "utf8"));
  const fixedInputs = project.targets["refresh-release-descriptors"].inputs.filter((input: string) => !input.startsWith("{workspaceRoot}/"));
  let badPlan = false, badInputs = false, release = true;
  const ports = {
    requireIssuedResourceControlInvocationV1: (actual: unknown, original: unknown) => { expect(actual).toBe(control); expect(original).toBe(invocation); },
    readNativeCallerAuthorityV1: () => ({ original: { buildMode: release ? "release" : "prototype" }, codeRoot: "/code", sourceRoot: "/repo" }),
    sameCallerCheckoutV1: () => true,
    normsComponentManifestPathsV1: () => owners.map(row => row.manifest.slice(1)),
    readFileSync: () => JSON.stringify({ targets: { "refresh-release-descriptors": { cache: false, metadata: { semio: { sourceInputObservation: "freshness" } }, inputs: [...fixedInputs, ...owners.slice(badInputs ? 1 : 0).map(row => "{workspaceRoot}/" + row.manifest.slice(1))] } } }),
    requireNormsRefreshDeclaredInputsV1: (target: unknown, manifests: string[]) => { requireNormsRefreshDeclaredInputsV1(target, manifests); events.push("inputs"); },
    join,
    parseComponentSourceOwnerV1: (manifest: string) => { const row = owners.find(owner => join("/repo", owner.manifest.slice(1)) === manifest)!; return { pluginId: row.pluginId, packageName: row.name }; },
    normsRefreshSelectionV1,
    withRepositoryCompilerRuntimeEntriesV1: async (root: string, actual: unknown, phase: unknown, body: () => Promise<void>) => { expect(root).toBe("/code"); expect(actual).toBe(invocation); expect(phase).toBe(control); events.push("runtime"); await body(); },
    repositoryCargoNetworkV1: () => ({}),
    describeComponentsV1: async (_root: string, _invocation: unknown, segments: readonly string[], _control: unknown, _network: unknown, requirePlan: (plan: unknown) => void, requireOutcome: (outcome: unknown) => void) => {
      events.push("describe"); expect(segments).toEqual([...owners.map(row => row.pluginId), "--profile", "release", "--facet", "model", "--snapshot-sources"]);
      requirePlan({ passes: [{ packages: badPlan ? [{ name: "other", manifest: "/other" }] : owners.map(({ name, manifest }) => ({ name, manifest: join("/repo", manifest.slice(1)) })) }] });
      requireOutcome({ staged: owners.map(owner => `${owner.name}:release`), failed: [] });
    },
  };
  const refresh = new Function(...Object.keys(ports), code)(...Object.values(ports));
  await refresh("/repo", invocation, control); expect(events).toEqual(["inputs", "runtime", "describe"]);
  badInputs = true; events.length = 0; await expect(refresh("/repo", invocation, control)).rejects.toThrow("Exact Norms refresh source inputs required"); expect(events).toEqual([]); badInputs = false;
  badPlan = true; await expect(refresh("/repo", invocation, control)).rejects.toThrow("exactly the declared Norms components");
  release = false; await expect(refresh("/repo", invocation, control)).rejects.toThrow("live Norms release Original");
});

test("the live authored Norms roster selects its six component manifests", async () => {
  const { join } = await import("node:path");
  const { normsComponentManifestPathsV1 } = await import("../../📸️source/🟦️.ts");
  const { parseComponentSourceOwnerV1 } = await import("../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts");
  const workspace = process.cwd(), paths = normsComponentManifestPathsV1();
  const owners = paths.map(path => { const manifest = join(workspace, path), owner = parseComponentSourceOwnerV1(manifest, workspace); return { pluginId: owner.pluginId, name: owner.packageName, manifest }; });
  const expected = fixture.cases.find(row => row.id === "six")!.ids;
  expect(owners.map(row => row.pluginId)).toEqual(expected);
  expect(normsRefreshSelectionV1(owners).segments.slice(0, owners.length)).toEqual(expected);
});

test("the declared refresh target enters the dedicated compiler launcher", async () => {
  const { readFileSync } = await import("node:fs"), ts = await import("typescript");
  const root = new URL("../../../", import.meta.url);
  const project = JSON.parse(readFileSync(new URL("📋️project.json", root), "utf8"));
  const target = project.targets["refresh-release-descriptors"];
  const { normsComponentManifestPathsV1 } = await import("../../📸️source/🟦️.ts");
  expect(() => requireNormsRefreshDeclaredInputsV1(target, normsComponentManifestPathsV1())).not.toThrow();
  expect(target.options.env.SEMIO_BUILD_MODE).toBe("release");
  expect(target.metadata.semio.executionSource.kind).toBe("live");
  expect(target.options.command).toBe("repo ./📇️catalog/✍️refresh/📜️script.ts");
  const launcher = readFileSync(new URL(target.options.command.slice("repo ".length), root), "utf8");
  const imports = ts.preProcessFile(launcher, true, true).importedFiles.map(file => file.fileName);
  expect(imports).toHaveLength(4);
  expect(imports).toContain("./🟦️.ts");
  expect(launcher).toContain("receiveScriptProcessInvocation(process.env");
});
