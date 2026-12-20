import type { ScriptInvocation } from "@semio-tech/process/routing";
import { dirname, resolve } from "node:path";
import { runCmd } from "@semio-tech/process/execution";

const variant = (value: string): string => value.split("-").map((part) => `${part[0]!.toUpperCase()}${part.slice(1)}`).join("");
type Lane = "artifact" | "config" | "draft" | "presence" | "transient" | "window-transient" | "child" | "host-only" | "interaction" | "ephemeral-write";
type Group = { status: "migrated"; execution: "bounded" | "file-import" | "resumable"; lanes: Lane[]; routes: string[] };
type Fixture = {
  schema: string;
  source: string;
  modules: string[];
  documentEnvelopeSource: string;
  pieceManifestSource: string;
  routeCount: number;
  migratedCount: number;
  modelImport: { source: string; rawFileBytes: number; dataUrlFramingBytes: number; dataUrlBytes: number; metadataBytes: number; wireBytes: number };
  limits: { rawBytes: number; workItems: number; chunkBytes: number; stepMicros: number; storeBytes: number; documentGrantBytes: number; documentMaximumBytes: number; documentMaximumBytesOwner: { source: string; symbol: string; envelopeSymbol: string; divisor: number } };
  groups: Group[];
  oracleCases: { bytes: number; expectedExtent: number | null }[];
  laws: Record<string, boolean | unknown[]>;
};
function exact(left: string[], right: string[]): boolean {
  return new Set(left).size === left.length && new Set(right).size === right.length && JSON.stringify([...left].sort()) === JSON.stringify([...right].sort());
}
function constantRoutes(source: string, symbol: string): string[] {
  const start = source.indexOf(`const ${symbol}`);
  const end = start < 0 ? -1 : source.indexOf("];", start);
  return start < 0 || end < start ? [] : [...source.slice(start, end + 2).matchAll(/"([A-Za-z][A-Za-z0-9]+)"/g)].map((match) => match[1]!);
}
function commandRows(source: string): string[] {
  return [...source.matchAll(/^\s*"([^"]+)" as "[^"]+" =>/gm)].map((match) => match[1]!);
}
function manifestRows(source: string, routes: string[]): Map<string, string> {
  const sweeps = [...source.matchAll(/\.interactive_jobs\(InteractiveJobClassification::([A-Za-z]+)\)/g)];
  if (sweeps.length > 1) return new Map();
  const sweep = sweeps[0];
  const rows = new Map<string, string>(sweep ? routes.map((route) => [route, sweep[1]!]) : []);
  for (const match of source.matchAll(/\.action_interactive_job\("([^"]+)",\s*InteractiveJobClassification::([A-Za-z]+)\)/g)) {
    rows.set(match[1]!, match[2]!);
  }
  return rows;
}
function registeredRoutes(root: string, pieceDeclarations: string): string[] {
  const source = root.includes("declare_piece_actions!(") ? `${root}\n${pieceDeclarations}` : root;
  return [...source.matchAll(/(?:\.(?:mutation_command|shell_command)|\binternal_(?:command|action)|\bActionDefinition::new|\bCommandDefinition::bounded_catalog)\("([A-Za-z][A-Za-z0-9]+)"/g)].map(match => match[1]!);
}
function publicationRows(source: string): { route: string; lanes: Lane[] }[] {
  return [...source.matchAll(/ArtifactToolPublicationContract \{ tool_id: "([^"]+)", lanes: &\[([^\]]*)\] \}/g)].map((match) => ({
    route: match[1]!,
    lanes: [...match[2]!.matchAll(/ArtifactToolPublicationLane::([A-Za-z]+)/g)].map((lane) => lane[1]! as Lane),
  }));
}
function proofRows(source: string): string[] {
  const rows: string[] = [];
  for (let start = source.indexOf("semio_plugin::bounded_first_step_tool_proofs!"); start >= 0; start = source.indexOf("semio_plugin::bounded_first_step_tool_proofs!", start + 1)) {
    const end = source.indexOf("\n    }", start);
    if (end < start) continue;
    for (const [entry] of source.slice(start, end).matchAll(/"[A-Za-z][A-Za-z0-9]+"(?:\s*\|\s*"[A-Za-z][A-Za-z0-9]+")*\s*=>/g)) {
      rows.push(...[...entry.matchAll(/"([A-Za-z][A-Za-z0-9]+)"/g)].map((match) => match[1]!));
    }
  }
  return rows;
}
function fixtureOracle(fixture: Fixture): boolean {
  const migrated = fixture.groups.flatMap((group) => group.routes);
  const modelImport = fixture.modelImport;
  const expectedExtent = (bytes: number) => bytes > fixture.limits.rawBytes ? null : Math.max(1, Math.ceil(bytes / fixture.limits.chunkBytes));
  return migrated.length === fixture.migratedCount
    && fixture.migratedCount === fixture.routeCount
    && new Set(migrated).size === fixture.routeCount
    && exact(fixture.groups.filter(group => group.execution === "file-import").flatMap(group => group.routes), ["importModelFile"])
    && modelImport.dataUrlBytes === 4 * Math.ceil(modelImport.rawFileBytes / 3) + modelImport.dataUrlFramingBytes
    && modelImport.wireBytes === modelImport.dataUrlBytes + modelImport.metadataBytes
    && fixture.groups.every((group) => group.status === "migrated" && group.routes.length > 0 && group.lanes.length > 0 && new Set(group.lanes).size === group.lanes.length && (!group.lanes.includes("host-only") || group.lanes.length === 1))
    && fixture.oracleCases.every((test) => expectedExtent(test.bytes) === test.expectedExtent)
    && Object.entries(fixture.laws).every(([law, value]) => law === "scanThenMonolithRoutes" ? Array.isArray(value) && value.length === 0 : value === true);
}
/** 📏️ The store's own member envelope maximum, read from its declaration, so the host bound is proven equal to the one source of truth. */
function ownerBytes(fixture: Fixture, ownerSource: string): boolean {
  const { symbol, envelopeSymbol, divisor } = fixture.limits.documentMaximumBytesOwner;
  const envelope = ownerSource.match(new RegExp(`pub const ${envelopeSymbol}: usize = ([0-9_]+);`));
  const derived = ownerSource.match(new RegExp(`pub const ${symbol}: usize = ${envelopeSymbol} / ${divisor};`));
  return envelope !== null && derived !== null && Number(envelope[1]!.replaceAll("_", "")) / divisor === fixture.limits.documentMaximumBytes;
}
function sourceOracle(fixture: Fixture, source: string, ownerSource: string): boolean {
  const migrated = fixture.groups.flatMap((group) => group.routes);
  const bounded = fixture.groups.filter((group) => group.execution === "bounded").flatMap((group) => group.routes);
  const fileImport = fixture.groups.filter((group) => group.execution === "file-import").flatMap((group) => group.routes);
  const resumable = fixture.groups.filter((group) => group.execution === "resumable").flatMap((group) => group.routes);
  const classifications = manifestRows(source, migrated);
  const publications = publicationRows(source);
  const publicationMap = new Map(publications.map((row) => [row.route, row.lanes]));
  return ownerBytes(fixture, ownerSource)
    && exact(commandRows(source), migrated)
    && source.includes(`const PROCESS3D_RETAINED_RAW_BYTES: usize = ${fixture.limits.rawBytes.toLocaleString("en-US").replace(",", "_")};`)
    && source.includes(`const PROCESS3D_RETAINED_WORK_ITEMS: usize = ${fixture.limits.workItems};`)
    && source.includes(`const PROCESS3D_SCAN_BYTES: usize = ${fixture.limits.chunkBytes};`)
    && source.includes(`const PROCESS3D_CONFIG_FILTER_STORE_BYTES: usize = ${fixture.limits.storeBytes.toLocaleString("en-US").replace(",", "_")};`)
    && source.includes(`const PROCESS3D_DOCUMENT_GRANT_BYTES: usize = ${fixture.limits.documentGrantBytes.toLocaleString("en-US").replace(",", "_")};`)
    && source.includes(`pub const PROCESS3D_DOCUMENT_MAXIMUM_BYTES: usize = store::os_store::owned_schema_decode::${fixture.limits.documentMaximumBytesOwner.symbol};`)
    && source.includes("PROCESS3D_CONFIG_STORE_MAXIMUM_BYTES: usize = PROCESS3D_CONFIG_FILTER_STORE_BYTES + PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES;")
    && source.includes("PROCESS3D_RESUMABLE_OUTPUT_BYTES: usize = PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES + PROCESS3D_CONFIG_MUTATION_ENVELOPE_BYTES;")
    && source.includes(`ToolExecutionContract::resumable(semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES, 64, 1, PROCESS3D_RESUMABLE_OUTPUT_BYTES, ${fixture.limits.stepMicros.toLocaleString("en-US").replace(",", "_")}, 1, 1)`)
    && classifications.size === fixture.routeCount
    && migrated.every((route) => classifications.get(route) === "Migrated")
    && exact(constantRoutes(source, "PROCESS3D_BOUNDED_TOOL_IDS"), bounded)
    && exact(constantRoutes(source, "PROCESS3D_MODEL_IMPORT_TOOL_IDS"), fileImport)
    && source.includes(`const PROCESS3D_MODEL_FILE_BYTES: u32 = ${fixture.modelImport.rawFileBytes.toLocaleString("en-US").replaceAll(",", "_")};`)
    && source.includes(`const PROCESS3D_MODEL_DATA_URL_BYTES: usize = (PROCESS3D_MODEL_FILE_BYTES as usize).div_ceil(3) * 4 + ${fixture.modelImport.dataUrlFramingBytes};`)
    && source.includes(`const PROCESS3D_MODEL_IMPORT_RAW_BYTES: usize = semio_s_artifact_process_process3d_io::PROCESS3D_MODEL_DATA_URL_BYTES + ${fixture.modelImport.metadataBytes.toLocaleString("en-US").replaceAll(",", "_")};`)
    && source.includes('"importModelFile" => PROCESS3D_MODEL_IMPORT_RAW_BYTES')
    && source.includes('"importModelFile" => process3d_model_import_contract()')
    && source.includes("ToolExecutionContract::bounded_first_step(PROCESS3D_MODEL_IMPORT_RAW_BYTES, PROCESS3D_RETAINED_WORK_ITEMS, 1,")
    && exact(constantRoutes(source, "PROCESS3D_RESUMABLE_TOOL_IDS"), resumable)
    && exact(proofRows(source), migrated)
    && exact(publications.map((row) => row.route), migrated)
    && fixture.groups.every((group) => group.routes.every((route) => exact(publicationMap.get(route) ?? [], group.lanes.map(variant))))
    && source.includes("struct Process3dResumableCommandWork")
    && source.includes("stage: \"process3d-config-prepare\"")
    && source.includes("fn checkpoint(&self")
    && source.includes("Process 3D checkpoint belongs to another registered tool")
    && source.includes("fn begin_close(&mut self)")
    && source.includes("fn terminal_is_empty(&self)")
    && source.includes("fn build_config_store_one_item_preparation_factory()")
    && source.includes("fn build_artifact_store_one_item_preparation_factory()")
    && source.includes("pub fn process3d_document_preparation_factory() -> store::ColdMutationApplyFactory<Process3dSnapshot, Process3dMutation>")
    && source.includes("store::ColdMutationApplyFactory::bounded(store::ColdPreparationBounds { maximum_bytes: PROCESS3D_DOCUMENT_MAXIMUM_BYTES,")
    && source.includes("Some(std::sync::Arc::new(process3d_document_preparation_factory()))")
    && source.includes("authority.prepare_one_item(edit")
    && source.includes("request.base_revision != request.authority.base_revision()")
    && source.split("fn cancel(&mut self)").length - 1 === 1
    && !source.includes("BatchOnlyPendingRewrite")
    && !source.includes("PROCESS3D_BATCH_ONLY_TOOL_IDS")
    && !source.includes("process3d-command-scan")
    && !source.includes("process3d_payload_chunk");
}

/** 🏃️ Runs the `TestScript` command under the caller's roots and invocation. */
export async function runTestScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>): Promise<void> {
  const pluginRoot = resolve(context.root, "../..");
  const standard = "🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any";
  const tests = [
    "🧪️tests/🧭️dev-route/🟦️.ts",
    "🧪️tests/🔬️bridge-hub-fixtures/🟦️.ts",
    "🧪️tests/👥️two-human/👥️two-peer.test.ts",
    "🧪️tests/👥️two-human/🧪️.ts",
    "🧪️tests/👥️two-human/capability-schema.test.ts",
    "🧪️tests/👥️two-human/machine-address.test.ts",
    `${standard}/✏️editor/📚️examples/🎬️demo-session/🧪️tests/🧩️example/🟦️.ts`,
    `${standard}/📚️examples/🎬️demo/🧪️tests/🧩️example/🟦️.ts`,
  ];
  runCmd(process.execPath, ["test", ...tests.map(path => resolve(pluginRoot, path))], { cwd: context.repoRoot });
  await checkRetainedRoutes(pluginRoot);
}

export async function checkRetainedRoutes(pluginRoot: string): Promise<void> {
  const fixture = await Bun.file(resolve(pluginRoot, "🗿️artifacts/🧊️process3d/🧪️tests/🧫️fixtures/⚖️retained-route-laws/🔣️.json")).json() as Fixture;
  if (!fixtureOracle(fixture)) throw new Error("Process3d retained route fixture failed its independent extent/partition oracle");
  const entry = resolve(pluginRoot, fixture.source);
  const rootSource = await Bun.file(entry).text();
  const pieceManifest = await Bun.file(resolve(pluginRoot, fixture.pieceManifestSource)).text();
  const registered = registeredRoutes(rootSource, pieceManifest);
  const routes = fixture.groups.flatMap(group => group.routes);
  if (!exact(registered.filter(route => routes.includes(route)), routes)) throw new Error("Process3d retained tools diverged from registered editor actions");
  const modules = await Promise.all(fixture.modules.map(async path => {
    if (!rootSource.includes(`#[path = "${path}"]`)) throw new Error(`Process3d route module is disconnected: ${path}`);
    return Bun.file(resolve(dirname(entry), path)).text();
  }));
  const modelSource = await Bun.file(resolve(pluginRoot, fixture.modelImport.source)).text();
  const envelopeSource = await Bun.file(resolve(pluginRoot, fixture.documentEnvelopeSource)).text();
  const ownerSource = await Bun.file(resolve(pluginRoot, fixture.limits.documentMaximumBytesOwner.source)).text();
  const source = [rootSource, ...modules, modelSource, envelopeSource].join("\n");
  if (!sourceOracle(fixture, source, ownerSource)) throw new Error("Process3d retained route source diverged from the strict fixture");
  const firstArtifact = "addStep";
  const hostileDeactivation = source.includes(".interactive_jobs(InteractiveJobClassification::Migrated)")
    ? source.replace(".interactive_jobs(InteractiveJobClassification::Migrated)", ".interactive_jobs(InteractiveJobClassification::BatchOnlyPendingRewrite)")
    : source.replace(new RegExp(`(\\.action_interactive_job\\("${firstArtifact}",\\s*InteractiveJobClassification::)Migrated`), "$1BatchOnlyPendingRewrite");
  const hostileUnclassified = source.includes(".interactive_jobs(InteractiveJobClassification::Migrated)")
    ? source.replace(".interactive_jobs(InteractiveJobClassification::Migrated)", "")
    : source.replace(new RegExp(`\\.action_interactive_job\\("${firstArtifact}",\\s*InteractiveJobClassification::Migrated\\)`), "");
  const hostileProof = source.replace(new RegExp(`^\\s*"${firstArtifact}" =>.*$`, "m"), "");
  const hostilePublication = `${source}\nArtifactToolPublicationContract { tool_id: "${firstArtifact}", lanes: &[ArtifactToolPublicationLane::HostOnly] }`;
  const hostileGrant = source.replace("PROCESS3D_DOCUMENT_GRANT_BYTES: usize = 4_096;", "PROCESS3D_DOCUMENT_GRANT_BYTES: usize = 524_288;");
  const hostilePartialGrant = source.replace("ColdPreparationBounds { maximum_bytes: PROCESS3D_DOCUMENT_MAXIMUM_BYTES,", "ColdPreparationBounds { maximum_bytes: usize::MAX,");
  const hostileImportLimit = source.replace('"importModelFile" => PROCESS3D_MODEL_IMPORT_RAW_BYTES', '"importModelFile" => PROCESS3D_RETAINED_RAW_BYTES');
  const hostileLiteralLimit = source.replace(/pub const PROCESS3D_DOCUMENT_MAXIMUM_BYTES: usize = [^;]+;/, "pub const PROCESS3D_DOCUMENT_MAXIMUM_BYTES: usize = 512 * 1_024;");
  const hostileOwner = ownerSource.replace(/(pub const ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES: usize = )[0-9_]+;/, "$1524_288;");
  const hostileDivisor = ownerSource.replace(/(pub const ARTIFACT_ENVELOPE_RETAINED_SNAPSHOT_MAXIMUM_BYTES: usize = ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES) \/ 2;/, "$1;");
  const hostileFixture = { ...fixture, migratedCount: fixture.migratedCount - 1 };
  if (
    hostileDeactivation === source
    || hostileUnclassified === source
    || hostileProof === source
    || hostileGrant === source
    || hostilePartialGrant === source
    || hostileImportLimit === source
    || hostileLiteralLimit === source
    || hostileLiteralLimit === source
    || hostileOwner === ownerSource
    || hostileDivisor === ownerSource
    || sourceOracle(fixture, hostileDeactivation, ownerSource)
    || sourceOracle(fixture, hostileUnclassified, ownerSource)
    || sourceOracle(fixture, hostileProof, ownerSource)
    || sourceOracle(fixture, hostilePublication, ownerSource)
    || sourceOracle(fixture, hostileGrant, ownerSource)
    || sourceOracle(fixture, hostilePartialGrant, ownerSource)
    || sourceOracle(fixture, hostileImportLimit, ownerSource)
    || sourceOracle(fixture, hostileLiteralLimit, ownerSource)
    || sourceOracle(fixture, source, hostileOwner)
    || sourceOracle(fixture, source, hostileDivisor)
    || fixtureOracle(hostileFixture)
  ) {
    throw new Error("Process3d retained route audit accepted hostile deactivation, missing proof, publication, grant, import-limit, or count drift");
  }
  console.error(`validated Process3d retained routes; routes=${fixture.routeCount}; migrated=${fixture.migratedCount}; bounded=${constantRoutes(source, "PROCESS3D_BOUNDED_TOOL_IDS").length}; fileImport=${constantRoutes(source, "PROCESS3D_MODEL_IMPORT_TOOL_IDS").length}; resumable=${constantRoutes(source, "PROCESS3D_RESUMABLE_TOOL_IDS").length}; batchOnly=0; scanThenMonolith=0; oracle=independent`);
}
