import type { ScriptInvocation } from "@semio-tech/process/routing";
import { resolveTestLevel } from "@semio-tech/process/test-budget";
import { join, resolve } from "node:path";
import { BundleLinter } from "@semio-tech/repo-lib/policy";
import { dependencyBoundaryBreachesForBundleDir, defineLint } from "@semio-tech/repo-lib/policy";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { runVitest } from "@semio-tech/repo-lib/testing";
import { readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";

export const policy = defineLint("@semio-tech/cad-js-modules", (_l: BundleLinter) => {
  const repoRoot = findWorkspaceRoot();
  return dependencyBoundaryBreachesForBundleDir(repoRoot, "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/⚙️engine");
});
const variant = (value: string): string => value.split("-").map((part) => `${part[0]!.toUpperCase()}${part.slice(1)}`).join("");
type RetainedAuditRoute = {
  id: string;
  disposition: "migrated" | "batchOnlyPendingRewrite";
};
type RetainedAuditFixture = {
  routeCount: number;
  excludedFrameworkRoutes: string[];
  admittedRoutes: string[];
  childEditRoutes: string[];
  ownChildRoutes: string[];
  routes: RetainedAuditRoute[];
  activation: { proofRows: number };
  limits: { rawBytes: number; decodedItems: number; workItems: number; outputBytes: number; stepMicros: number; closePageBytes: number };
  contract: { shape: string; rawWireBytesConstant: string; rawWireBytes: number; rawBytesPerTool: number; decodedItems: number; workUnitsPerStep: number; outputBytes: number; stepMicros: number; checkpointEverySteps: number; progressEverySteps: number };
};

/** 🏃️ Runs the `FixtureScript` command under the caller's roots and invocation. */
export async function runFixtureScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>, segments: string[]): Promise<void> {
  const { rest } = resolveTestLevel(segments);
  process.env.CAD_GENERATE_STEP_FIXTURES = "1";
  await runVitest(context.root, ["--configLoader", "runner", ...rest], "../../🧪️tests/🎚️config/🟦️.ts");
}

/** 🏃️ Runs the `GenerateScript` command under the caller's roots and invocation. */
export async function runGenerateScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>, extra: string[]): Promise<void> {
  const { bootstrapCadModules } = await import("../../../../🔌️plugins/📐️cad/🗿️artifacts/📐️cad/📦️packages/🟦️typescript/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🏃️runtime/🟦️.ts");
  const { defaultModelDefinitionId } = await import("../../../../🔨️modules/🌐️spatial-kernel/⚙️engine/📦️packages/🟦️typescript/📐️geometry/📥️definition-catalog/🟦️.ts");
  const { buildSpatialStatelyMachineCatalogView } = await import("../../../../🔌️plugins/📐️cad/🗿️artifacts/📐️cad/📦️packages/🟦️typescript/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎰️stately/🟦️.ts");
  bootstrapCadModules();
  let outPath = join(context.repoRoot, "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/📚️examples/🔣️machine.json");
  let modelDefinitionId = defaultModelDefinitionId();
  const interactionIds: string[] = [];
  for (let i = 0; i < extra.length; i++) {
    const a = extra[i]!;
    if (a === "--out" && extra[i + 1]) {
      outPath = resolve(context.root, extra[i + 1]!);
      i++;
      continue;
    }
    if (a === "--model-definition" && extra[i + 1]) {
      modelDefinitionId = extra[i + 1]!;
      i++;
      continue;
    }
    if (!a.startsWith("-")) interactionIds.push(a);
  }
  const doc = buildSpatialStatelyMachineCatalogView({
    modelDefinitionId,
    interactionIds: interactionIds.length > 0 ? interactionIds : undefined,
  });
  await Bun.write(outPath, `${JSON.stringify(doc, null, 2)}\n`);
  console.error(`wrote ${outPath} (${doc.machines.length} machine(s))`);
}

/** 🏃️ Runs the `RetainedAuditScript` command under the caller's roots and invocation. */
export async function runRetainedAuditScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>): Promise<void> {
  const fixturePath = resolve(context.root, "../../../../🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json");
  const ownerPath = resolve(context.root, "../../../../🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs");
  const fixture = (await Bun.file(fixturePath).json()) as RetainedAuditFixture;
  const owner = readModuleTreeSource(ownerPath);

  const wireConstantPath = resolve(context.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🦀️.rs");
  const wireConstantSource = await Bun.file(wireConstantPath).text();
  const underscored = (value: number): string => String(value).replace(/\B(?=(\d{3})+(?!\d))/g, "_");
  const commandBlock = owner.slice(owner.indexOf("semio_plugin::app_commands!"), owner.indexOf("/// 🌉️ Converts"));
  const commandIds = [...commandBlock.matchAll(/^\s*"([^"]+)"\s+as\s+/gm)].map((match) => match[1]!);
  const retainedToolBlock = owner.slice(owner.indexOf("const CAD_RETAINED_TOOL_IDS"), owner.indexOf("const CAD_RETAINED_COMMAND_SCHEMA"));
  const retainedToolIds = [...retainedToolBlock.matchAll(/"([^"]+)"/g)].map((match) => match[1]!);
  const unique = (ids: string[]): boolean => new Set(ids).size === ids.length;
  const semanticValid = (source: string, expected: RetainedAuditFixture): boolean => {
    const occurrences = (needle: string): number => source.split(needle).length - 1;
    const routeIds = expected.routes.map((route) => route.id);
    const contract = expected.contract;
    const sourceCommandIds = [...source.slice(source.indexOf("semio_plugin::app_commands!"), source.indexOf("/// 🌉️ Converts")).matchAll(/^\s*"([^"]+)"\s+as\s+/gm)].map((match) => match[1]!);
    const sourceToolBlock = source.slice(source.indexOf("const CAD_RETAINED_TOOL_IDS"), source.indexOf("const CAD_RETAINED_COMMAND_SCHEMA"));
    const sourceToolIds = [...sourceToolBlock.matchAll(/"([^"]+)"/g)].map((match) => match[1]!);
    const childEditBlock = source.slice(source.indexOf("const CAD_RETAINED_CHILD_EDIT_TOOL_IDS"), source.indexOf("/// 🫧️ The engagement steps"));
    const sourceChildEditIds = [...childEditBlock.matchAll(/"([^"]+)"/g)].map((match) => match[1]!);
    const childLaneIds = [...source.matchAll(/ArtifactToolPublicationContract \{ tool_id: "([^"]+)", lanes: &\[([^\]]*)\] \}/g)].filter((match) => match[2]!.includes("ArtifactToolPublicationLane::Child")).map((match) => match[1]!);
    const annotationPairs = [
      ...source.matchAll(/\.action_interactive_job\("([^"]+)", (?:semio_plugin::)?InteractiveJobClassification::(Migrated|BatchOnlyPendingRewrite)\)/g),
      ...source.matchAll(/CommandDefinition::bounded_catalog\("([^"]+)"[^\n]*\n\s*definition\.semantics\.execution\.interactive_job = (?:semio_plugin::)?InteractiveJobClassification::(Migrated|BatchOnlyPendingRewrite);/g),
    ].map((match) => `${match[1]}:${match[2]}`);
    const expectedPairs = routeIds.map((id, index) => `${id}:${variant(expected.routes[index]!.disposition)}`);
    const resumable = `ToolExecutionContract::resumable(${contract.rawWireBytesConstant}, ${contract.decodedItems}, ${contract.workUnitsPerStep}, ${underscored(contract.outputBytes)}, ${underscored(contract.stepMicros)}, ${contract.checkpointEverySteps}, ${contract.progressEverySteps})`;
    return expected.routeCount === routeIds.length
      && unique(routeIds)
      && unique(expected.admittedRoutes)
      && expected.admittedRoutes.every((id) => routeIds.includes(id))
      && expected.activation.proofRows === expected.admittedRoutes.length
      && JSON.stringify(sourceCommandIds) === JSON.stringify(routeIds)
      && JSON.stringify(annotationPairs.sort()) === JSON.stringify(expectedPairs.sort())
      && JSON.stringify(expected.excludedFrameworkRoutes) === JSON.stringify([])
      && JSON.stringify(sourceToolIds) === JSON.stringify(expected.admittedRoutes)
      && unique(expected.childEditRoutes)
      && expected.childEditRoutes.every((id) => expected.admittedRoutes.includes(id) && !expected.ownChildRoutes.includes(id))
      && JSON.stringify(sourceChildEditIds) === JSON.stringify(expected.childEditRoutes)
      && JSON.stringify([...childLaneIds].sort()) === JSON.stringify([...expected.childEditRoutes, ...expected.ownChildRoutes].sort())
      && source.includes("CadChildEditWork::new(tool_id)")
      && source.includes("impl ArtifactCommandWork<App> for CadChildEditWork")
      && source.includes("qualify_semio_model_prebuilt(preparation, &mut row.authority")
      && expected.limits.closePageBytes === expected.limits.outputBytes
      && contract.shape === "resumable"
      && contract.outputBytes === expected.limits.outputBytes
      && contract.stepMicros === expected.limits.stepMicros
      && contract.decodedItems === expected.limits.decodedItems
      && contract.rawBytesPerTool === expected.limits.rawBytes
      && contract.rawWireBytes >= contract.rawBytesPerTool
      && source.includes(`pub const CAD_RETAINED_RAW_BYTES: usize = ${underscored(contract.rawBytesPerTool)};`)
      && source.includes(resumable)
      && !source.includes("bounded_first_step(")
      && source.includes('factory: "CadRetainedCommandJobFactory"')
      && source.includes("impl ToolJobFactory for CadRetainedCommandJobFactory")
      && source.includes("impl ArtifactOwnedToolJobFactory for CadRetainedCommandJobFactory")
      && source.includes("type Owner = EditorApp<CadPlayApp>;")
      && source.includes("registry.register(CadRetainedCommandJobFactory::new(&controller))")
      && source.includes("fn build_config_store_one_item_preparation_factory()")
      && source.includes("fn build_artifact_store_one_item_preparation_factory()")
      && source.includes("CadConfigStorePreparationFactory")
      && source.includes("CadArtifactStorePreparationFactory")
      && source.includes("authority.prepare_one_item(edit, std::sync::Arc::new(post))")
      && source.includes("digest: prepared.edit_digest()")
      && occurrences('tool_id: "loadRawRequest", lanes: &[ArtifactToolPublicationLane::HostOnly]') === 1
      && !source.includes('factory: "BoundedFirstStepCommandJobFactory"');
  };
  if (!wireConstantSource.includes(`pub const CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES: usize = ${underscored(fixture.contract.rawWireBytes)};`)) throw new Error("CAD retained audit wire ceiling no longer matches the framework constant");
  if (!semanticValid(owner, fixture)) throw new Error("CAD retained audit fixture and canonical Rust owner diverged");

  const withoutLast = (ids: string[]): string[] => ids.slice(0, -1);
  const hostileFixtures: RetainedAuditFixture[] = [
    { ...fixture, routes: withoutLast(fixture.routes.map((route) => route.id)).map((id) => fixture.routes.find((route) => route.id === id)!) },
    { ...fixture, routeCount: fixture.routeCount + 1 },
    { ...fixture, routes: [...fixture.routes, { id: "ghostRoute", disposition: "migrated" }], routeCount: fixture.routeCount + 1 },
    { ...fixture, admittedRoutes: withoutLast(fixture.admittedRoutes) },
    { ...fixture, admittedRoutes: [...fixture.admittedRoutes, "ghostRoute"] },
    { ...fixture, childEditRoutes: withoutLast(fixture.childEditRoutes) },
    { ...fixture, childEditRoutes: [...fixture.childEditRoutes, "ghostRoute"] },
    { ...fixture, ownChildRoutes: [] },
    { ...fixture, activation: { ...fixture.activation, proofRows: fixture.activation.proofRows + 1 } },
    { ...fixture, contract: { ...fixture.contract, outputBytes: fixture.contract.outputBytes * 2 } },
    { ...fixture, contract: { ...fixture.contract, workUnitsPerStep: fixture.contract.workUnitsPerStep + 1 } },
    { ...fixture, contract: { ...fixture.contract, shape: "boundedFirstStep" } },
  ];
  const acceptedHostileFixtures = hostileFixtures.map((candidate, index) => semanticValid(owner, candidate) ? index : -1).filter((index) => index >= 0);
  if (acceptedHostileFixtures.length > 0) throw new Error(`CAD retained audit accepted hostile fixtures ${acceptedHostileFixtures.join(",")}`);

  const childEditBlock = owner.slice(owner.indexOf("const CAD_RETAINED_CHILD_EDIT_TOOL_IDS"), owner.indexOf("/// 🫧️ The engagement steps"));
  const lastTool = retainedToolIds[retainedToolIds.length - 1]!;
  const lastCommand = commandIds[commandIds.length - 1]!;
  const hostileSources = [
    owner.replace('factory: "CadRetainedCommandJobFactory"', 'factory: "BoundedFirstStepCommandJobFactory"'),
    owner.replace('.action_interactive_job("saveCurrent", InteractiveJobClassification::Migrated)', '.action_interactive_job("saveCurrent", InteractiveJobClassification::BatchOnlyPendingRewrite)'),
    owner.replace("fn build_config_store_one_item_preparation_factory()", "fn removed_config_store_one_item_preparation_factory()"),
    owner.replace('tool_id: "loadRawRequest", lanes: &[ArtifactToolPublicationLane::HostOnly]', 'tool_id: "loadRawRequest", lanes: &[ArtifactToolPublicationLane::Config]'),
    owner.replace(`ToolExecutionContract::resumable(${fixture.contract.rawWireBytesConstant}, ${fixture.contract.decodedItems}, ${fixture.contract.workUnitsPerStep}, ${underscored(fixture.contract.outputBytes)},`, () => `ToolExecutionContract::resumable(${fixture.contract.rawWireBytesConstant}, ${fixture.contract.decodedItems}, ${fixture.contract.workUnitsPerStep}, ${underscored(fixture.contract.outputBytes * 2)},`),
    owner.replace(`ToolExecutionContract::resumable(${fixture.contract.rawWireBytesConstant}, ${fixture.contract.decodedItems}`, () => `ToolExecutionContract::bounded_first_step(${fixture.contract.rawWireBytesConstant}, ${fixture.contract.decodedItems}`),
    owner.replace(retainedToolBlock, () => retainedToolBlock.replace(`"${lastTool}",`, "")),
    owner.replace(retainedToolBlock, () => retainedToolBlock.replace(/(\n\];)/, '\n    "ghostRoute",$1')),
    owner.replace(new RegExp(`^\\s*"${lastCommand}"\\s+as\\s+.*\\n`, "m"), ""),
    owner.replace("CadChildEditWork::new(tool_id)", "CadRetainedCommandWork { tool_id, consumed: false }"),
    owner.replace(childEditBlock, () => childEditBlock.replace('"translateSelection",', "")),
    owner.replace('tool_id: "deleteObject", lanes: &[ArtifactToolPublicationLane::Child]', 'tool_id: "deleteObject", lanes: &[ArtifactToolPublicationLane::Artifact]'),
    owner.replace("impl ToolJobFactory for CadRetainedCommandJobFactory", "impl ToolJobFactory for BoundedFirstStepCommandJobFactory"),
    owner.replace("impl ArtifactOwnedToolJobFactory for CadRetainedCommandJobFactory", "impl ArtifactOwnedToolJobFactory for BoundedFirstStepCommandJobFactory"),
    owner.replace("type Owner = EditorApp<CadPlayApp>;", "type Owner = CadPlayApp;"),
    owner.replace("registry.register(CadRetainedCommandJobFactory::new(&controller))", "registry.register(BoundedFirstStepCommandJobFactory::new(&controller))"),
  ];
  const unchanged = hostileSources.map((source, index) => source === owner ? index : -1).filter((index) => index >= 0);
  if (unchanged.length > 0) throw new Error(`CAD retained audit hostile source mutations did not change the source ${unchanged.join(",")}`);
  const acceptedHostile = hostileSources.map((source, index) => semanticValid(source, fixture) ? index : -1).filter((index) => index >= 0);
  if (acceptedHostile.length > 0) throw new Error(`CAD retained audit accepted hostile source mutations ${acceptedHostile.join(",")}`);
  console.error(`validated ${fixture.routes.length} CAD routes; admitted=${fixture.admittedRoutes.join(",")}; schema=Ajv`);
}
