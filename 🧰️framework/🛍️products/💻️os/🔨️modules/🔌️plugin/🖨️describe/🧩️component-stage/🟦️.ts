import {descriptorEmitterPinArgumentsV1} from "../🛠️emitter/📋️contract/🟦️.ts";
import {withDescriptorEmitterTaskV1} from "../🛠️emitter/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {readArtifactBytesV1} from "../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { scriptCompilerAdmissionControlV1, type CompilerAdmissionControl } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { buildModePolicy, readBuildMode } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { copyFileSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, isAbsolute, join, relative, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { NATIVE_BUILD_DRIVER_POLICY_V1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";
import { BundleScript } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { DESCRIPTOR_JSON_REL_PATH, findPluginCargoFiles, parseComponentSourceOwnerV1, parseVariantComponentSourceOwnerV1, type ComponentSourceOwnerV1 } from "../../📇️registry/🔎️discovery/🟦️.ts";
import { COMPONENT_PROFILE_POLICIES, COMPONENT_RECEIPT_SCHEMA_ID, COMPONENT_TARGET, SHIPPED_COMPONENT_PROFILE, componentDeliverableV1, componentProfileV1, componentProvenanceDigestsV1, rustToolchainIdentityV1, writeComponentReceiptV1, type ComponentDeliverableV1, type ComponentProfileV1, type ComponentReceiptV1 } from "../🏷️component-receipt/🟦️.ts";
import { decodeCargoProvenanceV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { fileSha256V1, STAGE_CACHE_POLICY_V1, stageCacheV1, type StageCacheV1, type StageRemoteV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import { CATALOG_DESCRIPTOR_MAX_BYTES } from "../../📇️registry/✅️catalog-verification/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { DESCRIPTOR_JSON_FILENAME, DESCRIPTOR_PACK_FILENAME } from "../🏗️component-build/🟦️.ts";
import { emitSemanticDescriptorV1, type DescriptorEmissionControlV1, type SemanticDescriptorEmissionV1 } from "../🛂️descriptor-emission/🟦️.ts";
import { actorPreparationPolicyV1, readOptionalActorImageV1 } from "../../📦️model/🌱️actor-preparation/🟦️.ts";
import type { DevVariantPluginV1 } from "../../../🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";
import describeArgumentsSchema from "./🧬️schema/🔣️arguments.json" with {type:"json"};

//#region 🔖️ComponentStage
/** 🪪️ One plugin or extension component crate as the describe stage sees it: its discovered source identity plus the
 * crate root its deliverables live under and the owner root its committed semantic descriptor pair lives at. */
export type ComponentStageTargetV1 = ComponentSourceOwnerV1 & Readonly<{ manifestPath: string; crateRoot: string; ownerRoot: string }>;

/** 🔍️ Admits the selected manifest through registry discovery, including the exact alternate manifest of a prepared variant component. */
export function componentStageTargetV1(repoRoot: string, manifest: string, prototype?: DevVariantPluginV1): ComponentStageTargetV1 {
  const manifestPath = resolve(repoRoot, manifest);
  const source = prototype ? parseVariantComponentSourceOwnerV1(manifestPath, repoRoot, prototype) : parseComponentSourceOwnerV1(manifestPath, repoRoot);
  const crateRoot = dirname(manifestPath);
  return Object.freeze({ ...source, manifestPath, crateRoot, ownerRoot: dirname(resolve(repoRoot, source.cratePath, ...DESCRIPTOR_JSON_REL_PATH)) });
}

/** 🗂️ Every discovered component crate, in plugin-id order — the selection `components describe --all` walks. */
export function componentStageTargetsV1(repoRoot: string): readonly ComponentStageTargetV1[] {
  return findPluginCargoFiles(repoRoot).map((path) => componentStageTargetV1(repoRoot, path)).sort((left, right) => left.pluginId.localeCompare(right.pluginId));
}

/** 🦀️ The one cargo invocation that links one component under one profile: exactly the unit the release driver's pass links
 * (`--lib`, the same target, the same per-package feature unification), so after a driver pass it is a fresh check. Only the
 * diagnostic `SEMIO_PLUGIN_SYMBOLS=1` build needs compiler arguments, hence `cargo rustc`. */
export function componentCargoV1(packageName: string, profile: ComponentProfileV1): Readonly<{ command: "build" | "rustc"; args: readonly string[]; environment: Readonly<Record<string, string>> }> {
  profile = componentProfileV1(profile);
  const args = ["-p", packageName, "--lib", "--target", COMPONENT_TARGET, "--profile", profile];
  const environment = { CARGO_UNSTABLE_FEATURE_UNIFICATION: "true", CARGO_RESOLVER_FEATURE_UNIFICATION: NATIVE_BUILD_DRIVER_POLICY_V1.featureUnification };
  return process.env.SEMIO_PLUGIN_SYMBOLS === "1" ? { command: "rustc", args: [...args, "--", "-C", "strip=none"], environment } : { command: "build", args, environment };
}

/** 🧭️ A bounded, path-addressed difference between two descriptor values, the canonical diff a refused describe prints. */
export function canonicalDescriptorDiffV1(committed: unknown, emitted: unknown, limit = 40): readonly string[] {
  const rows: string[] = [];
  const walk = (left: unknown, right: unknown, path: string): void => {
    if (rows.length >= limit || isDeepStrictEqual(left, right)) return;
    const objects = left !== null && right !== null && typeof left === "object" && typeof right === "object" && Array.isArray(left) === Array.isArray(right);
    if (!objects) {
      rows.push(`${path || "$"}: committed ${JSON.stringify(left)?.slice(0, 160) ?? "(absent)"} → shipped ${JSON.stringify(right)?.slice(0, 160) ?? "(absent)"}`);
      return;
    }
    const keys = Array.isArray(left) ? Array.from({ length: Math.max(left.length, (right as unknown[]).length) }, (_, index) => String(index)) : [...new Set([...Object.keys(left as object), ...Object.keys(right as object)])].sort();
    for (const key of keys) walk((left as Record<string, unknown>)[key], (right as Record<string, unknown>)[key], Array.isArray(left) ? `${path}[${key}]` : `${path}.${key}`);
  };
  walk(committed, emitted, "");
  return rows;
}

/** 🛂️ How the describe stage treats the committed pair: `verify` refuses any difference with a canonical diff (the shipped
 * `describe` target), `write` replaces the committed pair (`components describe`), `local` keeps the emitted pair beside
 * the iterate bytes and only reports a difference (`components iterate`). */
export type ComponentDescribeModeV1 = "verify" | "write" | "local";

/** 🖋️ Replaces both owner-root descriptor files and rolls back a failed JSON replacement. */
function publishSemanticPair(ownerRoot: string, emission: Pick<SemanticDescriptorEmissionV1,"packBytes"|"jsonBytes">): void {
  const pack = join(ownerRoot, DESCRIPTOR_PACK_FILENAME), json = join(ownerRoot, DESCRIPTOR_JSON_FILENAME);
  const scratch = mkdtempSync(join(ownerRoot, ".tmp-describe-"));
  const nextPack = join(scratch, "p"), nextJson = join(scratch, "j"), previousPack = join(scratch, "old");
  try {
    writeFileSync(nextPack, emission.packBytes, { flag: "wx" });
    writeFileSync(nextJson, emission.jsonBytes, { flag: "wx" });
    const hadPack = existsSync(pack);
    if (hadPack) copyFileSync(pack, previousPack);
    renameSync(nextPack, pack);
    try {
      renameSync(nextJson, json);
    } catch (publication) {
      try {
        if (hadPack) renameSync(previousPack, pack);
        else rmSync(pack, { force: true });
      } catch (rollback) {
        throw new AggregateError([publication, rollback], "Descriptor pair publication and rollback failed");
      }
      throw publication;
    }
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

/** ☁️ The remote producer of one describe stage: the emitter executable is shipped as an input pinned by the digest in the key (the worker checks it after placing the inputs), the component is the only other input and the files the emitter writes below `out/d` are strict-decoded here before the pair (and the actor image of a preparing describe) lands in the stage directory exactly as a local emission writes it. It answers `false` (the stage runs here) when offloading is switched off (`SEMIO_OFFLOAD=never`), the digest is no SHA-256, the pair does not verify or the fleet cannot take it, and never fails a stage.
 * @see ../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts */
export function describeStageRemoteV1(cache: StageCacheV1, deliverable: ComponentDeliverableV1, control: DescriptorEmissionControlV1, emitter: string, digest: string): StageRemoteV1 {
  return async (directory, signal) => {
    const environment = control.environment ?? process.env, scratch = mkdtempSync(join(dirname(deliverable.directory), ".describe-remote-"));
    try {
      const { offloadCommandV1, offloadModeV1 } = await import("../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts");
      if (offloadModeV1(environment) === "never" || !/^[0-9a-f]{64}$/u.test(digest)) return false;
      const landed = join(scratch, "landed"), outcome = await offloadCommandV1({ tool: { name: "descriptor-emitter", digest, file: emitter }, arguments: ["describe", "@root/in/component.wasm", "--out", "@root/out/d", ...(control.prepareActor ? ["--prepare-actor"] : [])], inputs: new Map([["in/component.wasm", deliverable.wasm]]), outputs: new Map(), directories: new Map([["out/d", landed]]), root: environment.SEMIO_UNIT_CACHE_ROOT ?? join(cache.root, ".offload"), environment, label: `describe ${basename(deliverable.wasm)}`, key: null, signal });
      if (outcome.kind !== "done") return false;
      verifySemanticDescriptorPairBytesV1(readFileSync(join(landed, DESCRIPTOR_JSON_FILENAME)), readFileSync(join(landed, DESCRIPTOR_PACK_FILENAME)));
      for (const name of [DESCRIPTOR_PACK_FILENAME, DESCRIPTOR_JSON_FILENAME, ...(control.prepareActor && existsSync(join(landed, actorPreparationPolicyV1.image)) ? [actorPreparationPolicyV1.image] : [])]) copyFileSync(join(landed, name), join(directory, name));
      return true;
    } catch { return false; } finally { rmSync(scratch, { recursive: true, force: true }); }
  };
}

/** 🛂️ The cached describe stage over one staged deliverable: the semantic descriptor pair exactly these bytes answer, keyed by the component's digest and the
 * emitter binary's digest, strict-decoded and refused when it names another component. */
export async function describeComponentStageV1(repoRoot: string, artifactContainmentRoot: string, target: ComponentStageTargetV1, deliverable: ComponentDeliverableV1, cache: StageCacheV1, control: DescriptorEmissionControlV1): Promise<SemanticDescriptorEmissionV1> {
 return withDescriptorEmitterTaskV1(control.emitter,control.invocation,async actualTool=>{
  const component=await fileSha256V1(deliverable.wasm),tool=actualTool.sha256;
  const output = mkdtempSync(join(dirname(deliverable.directory), ".describe-"));let primaryFailed=false;
  try {
    await cache.run({ stage: "describe", schemaVersion: control.prepareActor ? 2 : 1, inputs: { component }, tools: { emitter: tool } }, output, async (directory) => {
      const emission = await emitSemanticDescriptorV1(repoRoot, artifactContainmentRoot, { component: deliverable.wasm, artifactRoot: dirname(deliverable.directory) }, control);
      writeFileSync(join(directory, DESCRIPTOR_PACK_FILENAME), emission.packBytes);
      writeFileSync(join(directory, DESCRIPTOR_JSON_FILENAME), emission.jsonBytes);
      if (emission.actorImage) writeFileSync(join(directory, actorPreparationPolicyV1.image), emission.actorImage);
    }, control.compiler.signal, target.packageName, describeStageRemoteV1(cache, deliverable, control, actualTool.path, tool));
    const packBytes = await readArtifactBytesV1(join(output, DESCRIPTOR_PACK_FILENAME),CATALOG_DESCRIPTOR_MAX_BYTES,control.compiler.signal), jsonBytes = await readArtifactBytesV1(join(output, DESCRIPTOR_JSON_FILENAME),CATALOG_DESCRIPTOR_MAX_BYTES,control.compiler.signal), pair = verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes);
    if (pair.pluginId !== target.pluginId || pair.packageId !== target.packageId || pair.role !== target.role) throw new Error(`${target.pluginId}: the component describes ${pair.pluginId} (${pair.packageId}, ${pair.role})`);
    const actorImage = control.prepareActor ? await readOptionalActorImageV1(join(output, actorPreparationPolicyV1.image), control.compiler.signal) : undefined;
    return Object.freeze({ pluginId: pair.pluginId, packageId: pair.packageId, role: pair.role, version: pair.version, componentSha256: component, jsonBytes, packBytes, semanticSha256: pair.semanticSha256, ...(actualTool.pin ? {emitterPin:actualTool.pin} : {}), ...(actorImage ? {actorImage} : {}) });
  } catch(error){primaryFailed=true;throw error;}
  finally {try{rmSync(output,{recursive:true,force:true});}catch(error){if(!primaryFailed)throw error;}}
 });
}
/** ⚖️ Settles an emitted semantic pair against the committed pair by `mode` and resolves with the canonical drift (empty when equal). A `verify` refusal names
 * every differing path and the command that commits the shipped declaration. */
export function settleComponentDescriptorV1(repoRoot: string, target: ComponentStageTargetV1, deliverable: Pick<ComponentDeliverableV1,"profile"|"directory">, emission: Pick<SemanticDescriptorEmissionV1,"packBytes"|"jsonBytes">, mode: ComponentDescribeModeV1): readonly string[] {
  if (mode === "verify" && deliverable.profile !== SHIPPED_COMPONENT_PROFILE) throw new Error(`${target.pluginId}: only shipped ${SHIPPED_COMPONENT_PROFILE} bytes are verified against the committed descriptor`);
  if (mode === "local" && COMPONENT_PROFILE_POLICIES[deliverable.profile].shipped) throw new Error(`${target.pluginId}: a local describe is for the iterate profile only`);
  const committedPack = join(target.ownerRoot, DESCRIPTOR_PACK_FILENAME), committedJson = join(target.ownerRoot, DESCRIPTOR_JSON_FILENAME);
  const committed = existsSync(committedPack) && existsSync(committedJson) ? { pack: readFileSync(committedPack), json: readFileSync(committedJson) } : undefined;
  const equal = committed !== undefined && Buffer.from(committed.pack).equals(Buffer.from(emission.packBytes)) && Buffer.from(committed.json).equals(Buffer.from(emission.jsonBytes));
  const drift = equal ? [] : committed === undefined ? ["$: no committed descriptor pair"] : canonicalDescriptorDiffV1(JSON.parse(committed.json.toString("utf8")), JSON.parse(Buffer.from(emission.jsonBytes).toString("utf8")));
  const command = `repo run workspace:components -- describe ${target.pluginId}`;
  if (mode === "verify" && !equal) throw new Error(`${target.pluginId}: the shipped component describes a different semantic descriptor than the committed pair at ${relative(repoRoot, target.ownerRoot)}:\n  ${(drift.length ? drift : ["$: byte encoding differs"]).join("\n  ")}\ncommit the shipped declaration with: ${command}`);
  if (mode === "write" && !equal) publishSemanticPair(target.ownerRoot, emission);
  if (mode === "local") {
    mkdirSync(deliverable.directory, { recursive: true });
    writeFileSync(join(deliverable.directory, DESCRIPTOR_PACK_FILENAME), emission.packBytes);
    writeFileSync(join(deliverable.directory, DESCRIPTOR_JSON_FILENAME), emission.jsonBytes);
    if (!equal) console.warn(`[local-iterate] ${target.pluginId}: the iterated declaration differs from the committed pair (uncommitted; commit with \`${command} --profile prototype\`):\n  ${drift.join("\n  ")}`);
  }
  return drift;
}

const COMPONENTS_DESCRIBE_USAGE_V1 = "usage: components describe <plugin-id…>|--all [--profile release|prototype] [--facet model|browser] [--snapshot-sources|--snapshot-root <absolute-path>] [--minimum-lane-free <bytes>] [--published-emitter <binary:receipt:index>]";

/** 🎛️ Parses a component selection, delivery facet and optional source and storage requirements. */
export function componentsDescribeArgumentsV1(segments: readonly string[], mode: unknown = process.env.SEMIO_BUILD_MODE): Readonly<{ all: boolean; pluginIds: readonly string[]; profile: ComponentProfileV1; facet: "model" | "browser"; snapshotRoot?: string; snapshotSources?: true; minimumLaneFreeBytes?: number; publishedEmitter?: string }> {
  const emitterFlag = segments.indexOf("--published-emitter");
  const publishedEmitter = emitterFlag === -1 ? undefined : segments[emitterFlag + 1];
  if (emitterFlag !== -1 && !publishedEmitter) throw new Error(COMPONENTS_DESCRIBE_USAGE_V1);
  if (emitterFlag !== -1) segments = [...segments.slice(0, emitterFlag), ...segments.slice(emitterFlag + 2)];
  const captureFlag = segments.indexOf("--snapshot-sources"), snapshotFlag = segments.indexOf("--snapshot-root"), snapshotRoot = snapshotFlag === -1 ? undefined : segments[snapshotFlag + 1];
  if (captureFlag !== -1 && snapshotFlag !== -1) throw new Error(COMPONENTS_DESCRIBE_USAGE_V1);
  if (captureFlag !== -1) segments = [...segments.slice(0, captureFlag), ...segments.slice(captureFlag + 1)];
  const rootFlag = segments.indexOf("--snapshot-root");
  if (rootFlag !== -1 && (!snapshotRoot || !isAbsolute(snapshotRoot))) throw new Error(COMPONENTS_DESCRIBE_USAGE_V1);
  segments = rootFlag === -1 ? segments : [...segments.slice(0, rootFlag), ...segments.slice(rootFlag + 2)];
  const laneFlag = segments.indexOf("--minimum-lane-free");
  let minimumLaneFreeBytes: number | undefined;
  if (laneFlag !== -1) {
    const raw = segments[laneFlag + 1];
    if (raw === undefined || !/^[1-9][0-9]*$/u.test(raw)) throw new Error(COMPONENTS_DESCRIBE_USAGE_V1);
    minimumLaneFreeBytes = Number(raw);
    if (!Number.isSafeInteger(minimumLaneFreeBytes) || minimumLaneFreeBytes > describeArgumentsSchema.properties.minimumLaneFreeBytes.maximum) {
      throw new Error(COMPONENTS_DESCRIBE_USAGE_V1);
    }
    segments = [...segments.slice(0, laneFlag), ...segments.slice(laneFlag + 2)];
  }
  const flag = segments.indexOf("--profile");
  const profile = flag === -1 ? buildModePolicy(readBuildMode(mode)).cargoProfile : componentProfileV1(segments[flag + 1]);
  if (publishedEmitter !== undefined) descriptorEmitterPinArgumentsV1(publishedEmitter, profile, process.platform);
  const withoutProfile = flag === -1 ? segments : [...segments.slice(0, flag), ...segments.slice(flag + 2)];
  const facetFlag = withoutProfile.indexOf("--facet");
  const facet = facetFlag === -1 ? "model" : withoutProfile[facetFlag + 1];
  if (facet !== "model" && facet !== "browser") throw new Error(COMPONENTS_DESCRIBE_USAGE_V1);
  const rest = facetFlag === -1 ? withoutProfile : [...withoutProfile.slice(0, facetFlag), ...withoutProfile.slice(facetFlag + 2)];
  const all = rest.length === 1 && rest[0] === "--all";
  if (!all && (rest.length === 0 || rest.some((value) => !/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(value)))) throw new Error(COMPONENTS_DESCRIBE_USAGE_V1);
  return Object.freeze({ all, pluginIds: Object.freeze(all ? [] : [...rest]), profile, facet, ...(snapshotRoot === undefined ? {} : { snapshotRoot }), ...(captureFlag === -1 ? {} : { snapshotSources: true as const }), ...(minimumLaneFreeBytes === undefined ? {} : { minimumLaneFreeBytes }), ...(publishedEmitter === undefined ? {} : { publishedEmitter }) });
}

/** 🔁️ The rotating profile-independence sample: `count` components chosen by `seed`, deterministic for one catalog. */
export function profileIndependenceSampleV1(targets: readonly ComponentStageTargetV1[], count: number, seed: number): readonly ComponentStageTargetV1[] {
  const ordered = [...targets].sort((left, right) => left.pluginId.localeCompare(right.pluginId));
  const start = ((seed % ordered.length) + ordered.length) % Math.max(1, ordered.length);
  const stride = Math.max(1, Math.floor(ordered.length / Math.max(1, count)));
  return Object.freeze(Array.from({ length: Math.min(count, ordered.length) }, (_, index) => ordered[(start + index * stride) % ordered.length]!));
}

//#endregion 🔖️ComponentStage
