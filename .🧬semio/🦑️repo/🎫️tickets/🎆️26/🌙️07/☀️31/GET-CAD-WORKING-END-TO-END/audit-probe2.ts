import { readModuleTreeSource } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📚️compiler/📖️syntax/🌳️module-tree/🟦️.ts";
const R = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any";
const fixture:any = await Bun.file(`${R}/🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json`).json();
const source = readModuleTreeSource(`${R}/✏️editor/🦀️.rs`);
const expected = fixture; const variant = (value: string): string => value.split("-").map((part) => `${part[0]!.toUpperCase()}${part.slice(1)}`).join("");
const unique = (ids: string[]): boolean => new Set(ids).size === ids.length;
const underscored = (value: number): string => String(value).replace(/\B(?=(\d{3})+(?!\d))/g, "_");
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

const clauses: [string, () => boolean][] = [
  ['expected.routeCount === routeIds.length', () => expected.routeCount === routeIds.length],
  ['unique(routeIds)', () => unique(routeIds)],
  ['unique(expected.admittedRoutes)', () => unique(expected.admittedRoutes)],
  ['expected.admittedRoutes.every((id) => routeIds.includes(id))', () => expected.admittedRoutes.every((id) => routeIds.includes(id))],
  ['expected.activation.proofRows === expected.admittedRoutes.length', () => expected.activation.proofRows === expected.admittedRoutes.length],
  ['JSON.stringify(sourceCommandIds) === JSON.stringify(routeIds)', () => JSON.stringify(sourceCommandIds) === JSON.stringify(routeIds)],
  ['JSON.stringify(annotationPairs.sort()) === JSON.stringify(expectedPair', () => JSON.stringify(annotationPairs.sort()) === JSON.stringify(expectedPairs.sort())],
  ['JSON.stringify(expected.excludedFrameworkRoutes) === JSON.stringify([]', () => JSON.stringify(expected.excludedFrameworkRoutes) === JSON.stringify([])],
  ['JSON.stringify(sourceToolIds) === JSON.stringify(expected.admittedRout', () => JSON.stringify(sourceToolIds) === JSON.stringify(expected.admittedRoutes)],
  ['unique(expected.childEditRoutes)', () => unique(expected.childEditRoutes)],
  ['expected.childEditRoutes.every((id) => expected.admittedRoutes.include', () => expected.childEditRoutes.every((id) => expected.admittedRoutes.includes(id) && !expected.ownChildRoutes.includes(id))],
  ['JSON.stringify(sourceChildEditIds) === JSON.stringify(expected.childEd', () => JSON.stringify(sourceChildEditIds) === JSON.stringify(expected.childEditRoutes)],
  ['JSON.stringify([...childLaneIds].sort()) === JSON.stringify([...expect', () => JSON.stringify([...childLaneIds].sort()) === JSON.stringify([...expected.childEditRoutes, ...expected.ownChildRoutes].sort())],
  ['source.includes("CadChildEditWork::new(tool_id)")', () => source.includes("CadChildEditWork::new(tool_id)")],
  ['source.includes("impl ArtifactCommandWork<App> for CadChildEditWork")', () => source.includes("impl ArtifactCommandWork<App> for CadChildEditWork")],
  ['source.includes("qualify_semio_model_prebuilt(preparation, &mut row.au', () => source.includes("qualify_semio_model_prebuilt(preparation, &mut row.authority")],
  ['expected.limits.closePageBytes === expected.limits.outputBytes', () => expected.limits.closePageBytes === expected.limits.outputBytes],
  ['contract.shape === "resumable"', () => contract.shape === "resumable"],
  ['contract.outputBytes === expected.limits.outputBytes', () => contract.outputBytes === expected.limits.outputBytes],
  ['contract.stepMicros === expected.limits.stepMicros', () => contract.stepMicros === expected.limits.stepMicros],
  ['contract.decodedItems === expected.limits.decodedItems', () => contract.decodedItems === expected.limits.decodedItems],
  ['contract.rawBytesPerTool === expected.limits.rawBytes', () => contract.rawBytesPerTool === expected.limits.rawBytes],
  ['contract.rawWireBytes >= contract.rawBytesPerTool', () => contract.rawWireBytes >= contract.rawBytesPerTool],
  ['source.includes(`pub(super) const CAD_RETAINED_RAW_BYTES: usize = ${un', () => source.includes(`pub(super) const CAD_RETAINED_RAW_BYTES: usize = ${underscored(contract.rawBytesPerTool)};`)],
  ['source.includes(resumable)', () => source.includes(resumable)],
  ['!source.includes("bounded_first_step(")', () => !source.includes("bounded_first_step(")],
  ['source.includes(\'factory: "CadRetainedCommandJobFactory"\')', () => source.includes('factory: "CadRetainedCommandJobFactory"')],
  ['source.includes("impl ToolJobFactory for CadRetainedCommandJobFactory"', () => source.includes("impl ToolJobFactory for CadRetainedCommandJobFactory")],
  ['source.includes("impl ArtifactOwnedToolJobFactory for CadRetainedComma', () => source.includes("impl ArtifactOwnedToolJobFactory for CadRetainedCommandJobFactory")],
  ['source.includes("type Owner = EditorApp<CadPlayApp>;")', () => source.includes("type Owner = EditorApp<CadPlayApp>;")],
  ['source.includes("registry.register(CadRetainedCommandJobFactory::new(&', () => source.includes("registry.register(CadRetainedCommandJobFactory::new(&controller))")],
  ['source.includes("fn build_config_store_one_item_preparation_factory()"', () => source.includes("fn build_config_store_one_item_preparation_factory()")],
  ['source.includes("fn build_artifact_store_one_item_preparation_factory(', () => source.includes("fn build_artifact_store_one_item_preparation_factory()")],
  ['source.includes("CadConfigStorePreparationFactory")', () => source.includes("CadConfigStorePreparationFactory")],
  ['source.includes("CadArtifactStorePreparationFactory")', () => source.includes("CadArtifactStorePreparationFactory")],
  ['source.includes("authority.prepare_one_item(edit, std::sync::Arc::new(', () => source.includes("authority.prepare_one_item(edit, std::sync::Arc::new(post))")],
  ['source.includes("digest: prepared.edit_digest()")', () => source.includes("digest: prepared.edit_digest()")],
  ['occurrences(\'tool_id: "loadRawRequest", lanes: &[ArtifactToolPublicati', () => occurrences('tool_id: "loadRawRequest", lanes: &[ArtifactToolPublicationLane::HostOnly]') === 1],
  ['!source.includes(\'factory: "BoundedFirstStepCommandJobFactory"\')', () => !source.includes('factory: "BoundedFirstStepCommandJobFactory"')]
];
for (const [n,f] of clauses) { let r:any; try { r=f(); } catch(e){ r='THROW '+e } if (r!==true) console.log('FAIL', n, r); }
console.log('done', clauses.length);
