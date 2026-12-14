/** 🩺️ Catalog check CLI v2: validates assets and runs the whole pipeline at every authored scale, reporting issues, non-finite values, equilibrium residuals and print suitability.
 *
 * `repo tools exec bun -- <this file> [--asset <id>] [--category <id>] [--file <asset json>] [--catalog <root>] [--samples 9] [--profile <id>] [--no-physics] [--volumes [--volume-rules a,b]] [--moments report|gate]`
 *
 * Per asset: `validateAsset`, `validateRendition` for every rendition file of its folder (the style registry is validated and the manifest `styles` are compared with the files in the whole-catalog run); for every authored representation the measured suitability under the print profile (default `office-laser`); every named pose and `samples` instants per clip
 * are evaluated at every authored scale, solved thermally and structurally once (the physics does not depend on the scale) and depicted in all seven views and all three viewpoints (elevation, front, plan) at every authored scale; unavailable
 * scales are listed with their reason. The force balance of a clip is also solved at every instant of {@link balanceInstants}: a force the supports cannot hold near a key or a contact switch lies between evenly spaced times. With `--moments report` the moment balance of every clip (the rule of ⚖️moment, residual moment about the centre of mass within the weight times 1 mm) is listed per asset without failing it, with `--moments gate` it fails the asset; the rule is off by default until the assets pass (`⚖️moment/🟦️.ts` measures the whole catalog). Without `--asset`/`--category` the manifest is validated against all assets too. `✓`/`✗` per asset; exit code 1 when any asset fails.
 * With `--asset` or `--category` no process holds the catalog (375 documents, 2.1 GB resident when parsed together): the documents are read one at a time, a checked asset is held with the assets its unavailable representations name as alternatives and released before the next. Only the run over the whole catalog, which validates the manifest against all assets, loads them together.
 *
 * @see ../🟦️.ts — semantic validation
 * @see ../../🖨️representation/🟦️.ts — suitability
 * @see ../../🔗️contracts/🟦️.ts — the pipeline contracts */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument, AuthoredRepresentation, Clip, PrintProfile, ScaleDenominator } from "../../../🧬️schema/🟦️.ts";
import { SCALE_DENOMINATORS, PLANAR_VIEWPOINTS, STYLE_IDS } from "../../../🧬️schema/🟦️.ts";
import { VIEWS, type EvaluatedState, type EvaluationQuery, type JobControl, type StructuralResult, type Suitability } from "../../🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict, depictDrawing } from "../../🎨️depiction/🟦️.ts";
import { drawingsOf, planOf } from "../../🎨️depiction/🏛️drawing/🟦️.ts";
import { evaluate } from "../../🧮️evaluation/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, PRINT_PROFILES, measureSuitability } from "../../🖨️representation/🟦️.ts";
import { solveStructure } from "../../🏗️structure/🟦️.ts";
import { solveThermalAt } from "../../🌡️thermal/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles, availableStyles, availableStylesByAsset, loadCatalogFromFiles, loadEnvironments, loadStyles, readRendition, type LoadedStyle } from "../📥️files/🟦️.ts";
import { type Issue, validateAsset, validateManifest } from "../🟦️.ts";
import { validateRendition, validateStyle } from "../🎭️styles/🟦️.ts";
import { momentProblems } from "./⚖️moment/🟦️.ts";
import { VOLUME_RULES, checkVolumes, type VolumeRule } from "../🧊️volumes/🟦️.ts";

/** 🎛️ What a check run needs besides the asset. */
export type CheckOptions = { readonly samples?: number; readonly profile?: PrintProfile; readonly assets?: ReadonlyMap<string, Asset>; readonly environments?: ReadonlySet<string>; readonly physics?: boolean; readonly volumes?: readonly VolumeRule[]; readonly moments?: "report" | "gate" };

/** 📋️ The outcome of checking one asset: problems (empty = ✓) and report lines (suitability and unavailable scales). */
export type CheckReport = { readonly problems: readonly string[]; readonly lines: readonly string[]; readonly issues: readonly Issue[]; readonly scales: readonly ScaleReport[] };

/** 📏️ The decision and measured suitability of one preset scale of an asset. */
export type ScaleReport = { readonly denominator: ScaleDenominator; readonly status: "authored" | "unavailable"; readonly suitability?: Suitability; readonly error?: string };

const UNCHECKED: PrintProfile = { id: "unchecked", title: { en: "Unchecked", de: "Ungeprüft" }, description: { en: "Diagnostic profile without limits.", de: "Diagnoseprofil ohne Grenzen." }, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0, source: "illustrative" };

function nonFinite(value: unknown, path = ""): string | null {
  if (typeof value === "number") return Number.isFinite(value) ? null : path;
  if (value === null || typeof value !== "object") return null;
  for (const [key, child] of Object.entries(value)) {
    if (key === "asset") continue;
    const found = nonFinite(child, `${path}.${key}`);
    if (found) return found;
  }
  return null;
}

function ballistic(asset: Asset, query: EvaluationQuery, phase: string | null): boolean {
  if (query.kind === "pose") return asset.poses.find((pose) => pose.id === query.pose)?.contacts.length === 0 && asset.structure.supports.length === 0;
  if (query.kind !== "clip") return false;
  return asset.clips.find((clip) => clip.id === query.clip)?.phases.some((candidate) => candidate.id === phase && candidate.ballistic === true) ?? false;
}

const evenTimes = (clip: Clip, samples: number): number[] => Array.from({ length: samples }, (_, i) => (clip.durationS * i) / Math.max(1, samples - 1));

function queriesOf(asset: Asset, samples: number): EvaluationQuery[] {
  return [
    ...asset.poses.filter((pose) => !pose.key).map((pose): EvaluationQuery => ({ kind: "pose", pose: pose.id })),
    ...asset.clips.flatMap((clip) => evenTimes(clip, samples).map((timeS): EvaluationQuery => ({ kind: "clip", clip: clip.id, timeS }))),
  ];
}

const labelOf = (query: EvaluationQuery): string => (query.kind === "pose" ? `pose ${query.pose}` : query.kind === "clip" ? `clip ${query.clip}@${query.timeS.toFixed(3)}` : "transition");

function balanceProblemsOf(asset: Asset, query: EvaluationQuery, physical: EvaluatedState, structure: StructuralResult): string[] {
  const tolerance = Math.max(1e-6, structure.totalMassKg * structure.gravityMS2 * 1e-6);
  const supported = structure.reactions.some((reaction) => reaction.active);
  return [
    ...(!supported && !ballistic(asset, query, physical.phase) ? [`${labelOf(query)}: no active support outside a ballistic phase`] : []),
    ...(supported && (Math.abs(structure.residual.fxN) > tolerance || Math.abs(structure.residual.fyN) > tolerance) ? [`${labelOf(query)}: force residual ${structure.residual.fxN.toExponential(2)}, ${structure.residual.fyN.toExponential(2)} N`] : []),
  ];
}

/** ⏱️ The instants at which the force balance of a clip is checked, ascending: the `samples` evenly spaced times, its start and end, every key, contact, phase and event time and the midpoint between each two neighbours of those. A velocity step at a key of stepwise easing or a contact switch asks for a force only within a few milliseconds, between evenly spaced times. */
export function balanceInstants(clip: Clip, samples: number): number[] {
  const marks = [0, clip.durationS, ...clip.keys.map((key) => key.t), ...clip.contacts.flatMap((span) => [span.fromS, span.toS]), ...clip.phases.flatMap((phase) => [phase.fromS, phase.toS]), ...clip.events.map((event) => event.t)].filter((timeS) => timeS >= 0 && timeS <= clip.durationS).sort((a, b) => a - b);
  const distinct = marks.filter((timeS, at) => at === 0 || timeS - marks[at - 1]! > 1e-9);
  const all = [...distinct.flatMap((timeS, at) => (at === 0 ? [timeS] : [(distinct[at - 1]! + timeS) / 2, timeS])), ...evenTimes(clip, samples)].sort((a, b) => a - b);
  return all.filter((timeS, at) => at === 0 || timeS - all[at - 1]! > 1e-9);
}

/** ⚖️ The force balance problems of a clip at the given instants: a force residual above a millionth of the weight, or no active support outside a phase the clip declares ballistic. Evaluation and structure only, no depiction. */
export function balanceProblems(asset: Asset, clip: Clip, times: readonly number[], control: JobControl = {}): string[] {
  return times.flatMap((timeS, index) => {
    control.signal?.throwIfAborted();
    control.progress?.(index, times.length, asset.title);
    const query: EvaluationQuery = { kind: "clip", clip: clip.id, timeS };
    try {
      const physical = evaluate(asset, query);
      return balanceProblemsOf(asset, query, physical, solveStructure(physical));
    } catch (error) {
      return [`${labelOf(query)}: ${(error as Error).message}`];
    }
  });
}

function describe(suitability: Suitability): string {
  const mm = (value: number): string => (Number.isFinite(value) ? value.toFixed(3) : "–");
  return `${suitability.suitable ? "suitable" : "UNSUITABLE"} under ${suitability.profile.id}: min stroke ${mm(suitability.minStrokeMm)} mm, min gap ${mm(suitability.minGapMm)} mm, min feature ${mm(suitability.minFeatureMm)} mm`;
}

/** 📐️ Checks one asset end to end: validation, suitability per authored scale, evaluation, thermal, structure and all seven views at every authored scale. */
export function checkAssetDetailed(asset: Asset, options: CheckOptions = {}, control: JobControl = {}): CheckReport {
  const samples = options.samples ?? 9;
  const physics = options.physics ?? true;
  const profile = options.profile ?? DEFAULT_PRINT_PROFILE;
  const lines: string[] = [];
  const issues = validateAsset(asset, { ...(options.assets === undefined ? {} : { assets: options.assets }), ...(options.environments === undefined ? {} : { environments: options.environments }) });
  const problems = issues.map((issue) => `${issue.code} ${issue.path}: ${issue.message.en}`);
  const scales: ScaleReport[] = [];
  if (options.volumes !== undefined) for (const finding of checkVolumes(asset, { rules: options.volumes }, control)) problems.push(`${finding.rule}${finding.scale === undefined ? "" : ` 1:${finding.scale}`} ${finding.code} ${finding.path}: ${finding.message.en}`);
  for (const support of asset.structure.supports) {
    const offInPose = asset.poses.some((pose) => pose.contacts.includes(support)) && asset.poses.some((pose) => pose.contacts.length > 0 && !pose.contacts.includes(support));
    const offInClip = asset.clips.some((clip) => {
      const spans = clip.contacts.filter((span) => span.anchor === support);
      return spans.length > 0 && spans.reduce((sum, span) => sum + span.toS - span.fromS, 0) < clip.durationS - 1e-9;
    });
    if (offInPose || offInClip) problems.push(`support-switched structure.supports: ${support} is permanent but switched off by a pose or clip contact span`);
  }
  const authored: ScaleDenominator[] = [];
  for (const denominator of SCALE_DENOMINATORS) {
    const rep = asset.representations[`${denominator}`];
    if (rep === undefined) continue;
    if (rep.status === "unavailable") {
      scales.push({ denominator, status: "unavailable" });
      lines.push(`1:${denominator} unavailable (${rep.limitingFeature.en}, ${rep.limitingSizeM} m): ${rep.reason.en}`);
      continue;
    }
    authored.push(denominator);
    try {
      const suitability = measureSuitability(asset, rep, denominator, profile);
      scales.push({ denominator, status: "authored", suitability });
      lines.push(`1:${denominator} authored, ${describe(suitability)}`);
      for (const violation of suitability.violations.slice(0, 6)) problems.push(`suitability-${violation.check} 1:${denominator} ${violation.shapes.join("+")}: ${violation.measuredMm.toFixed(3)} mm < ${violation.requiredMm} mm`);
      for (const drawing of drawingsOf(rep)) {
        const plan = planOf(asset, denominator, drawing.id);
        const drawn = measureSuitability(plan.asset, plan.asset.representations[`${denominator}`] as AuthoredRepresentation, denominator, profile);
        lines.push(`1:${denominator} drawing ${drawing.id}: ${describe(drawn)}`);
        for (const violation of drawn.violations.slice(0, 6)) problems.push(`suitability-${violation.check} 1:${denominator} drawing ${drawing.id} ${violation.shapes.join("+")}: ${violation.measuredMm.toFixed(3)} mm < ${violation.requiredMm} mm`);
      }
    } catch (error) {
      scales.push({ denominator, status: "authored", error: (error as Error).message });
      lines.push(`1:${denominator} authored, suitability not measurable: ${(error as Error).message}`);
      problems.push(`suitability-error 1:${denominator}: ${(error as Error).message}`);
    }
  }
  if (issues.length) return { problems, lines, issues, scales };
  for (const denominator of authored) {
    for (const drawing of drawingsOf(asset.representations[`${denominator}`] as AuthoredRepresentation))
      for (const view of ["dark-line", "light-solid"] as const)
        try {
          const scene = depictDrawing(asset, denominator, drawing.id, { ...defaultDepictionOptions("realistic", view, "en", denominator), profile: UNCHECKED });
          const path = nonFinite(scene.layers);
          if (path) problems.push(`1:${denominator} drawing ${drawing.id} ${view}: non-finite scene${path}`);
          if (scene.layers.every((layer) => layer.items.length === 0)) problems.push(`1:${denominator} drawing ${drawing.id} ${view}: empty scene`);
        } catch (error) {
          problems.push(`1:${denominator} drawing ${drawing.id} ${view}: ${(error as Error).message}`);
        }
  }
  const queries = queriesOf(asset, samples);
  queries.forEach((query, index) => {
    control.signal?.throwIfAborted();
    control.progress?.(index, queries.length, asset.title);
    const label = labelOf(query);
    try {
      const physical = evaluate(asset, query);
      const thermal = physics ? solveThermalAt(asset, query) : undefined;
      const structure = physics ? solveStructure(physical) : undefined;
      if (structure !== undefined) problems.push(...balanceProblemsOf(asset, query, physical, structure));
      for (const [name, value] of [["state", physical], ["thermal", thermal], ["structure", structure]] as const) {
        const path = nonFinite(value);
        if (path) problems.push(`${label}: non-finite ${name}${path}`);
      }
      for (const denominator of authored) {
        const state = evaluate(asset, query, { kind: "scale", scale: { denominator } });
        for (const viewpoint of PLANAR_VIEWPOINTS) {
          if (state.shapes[viewpoint].length === 0) problems.push(`${label} 1:${denominator} ${viewpoint}: no shapes`);
          for (const view of physics ? VIEWS : VIEWS.slice(0, 4)) {
            const scene = depict(state, { ...defaultDepictionOptions("realistic", view, "en", denominator, viewpoint), profile: UNCHECKED }, { ...(thermal ? { thermal } : {}), ...(structure ? { structure } : {}) });
            const path = nonFinite(scene.layers);
            if (path) problems.push(`${label} 1:${denominator} ${viewpoint} ${view}: non-finite scene${path}`);
            if (scene.layers.every((layer) => layer.items.length === 0)) problems.push(`${label} 1:${denominator} ${viewpoint} ${view}: empty scene`);
          }
        }
      }
    } catch (error) {
      problems.push(`${label}: ${(error as Error).message}`);
    }
  });
  if (physics)
    for (const clip of asset.clips) {
      const even = evenTimes(clip, samples);
      problems.push(...balanceProblems(asset, clip, balanceInstants(clip, samples).filter((timeS) => even.every((sampled) => Math.abs(sampled - timeS) > 1e-9)), control));
      if (options.moments !== undefined) {
        const found = momentProblems(asset, clip, balanceInstants(clip, samples), control);
        if (options.moments === "gate") problems.push(...found);
        else lines.push(...found.slice(0, 6).map((line) => `moment (not gated) ${line}`), ...(found.length > 6 ? [`moment (not gated) clip ${clip.id}: ${found.length - 6} more instants over tolerance`] : []));
      }
    }
  return { problems, lines, issues, scales };
}

/** 📤️ The problems of {@link checkAssetDetailed}, for callers that only need the verdict. */
export function checkAsset(asset: Asset, samples = 9, options: Omit<CheckOptions, "samples"> = {}): string[] {
  return [...checkAssetDetailed(asset, { ...options, samples }).problems];
}

/** 📖️ The asset of one document file. */
const readAsset = (path: string): Asset => (JSON.parse(readFileSync(path, "utf8")) as AssetDocument).asset;

/** 🎣️ The assets with the given ids, each read alone: first the document of the folder that carries the id (the contract of the archive), then, for an id no folder carries, the other documents one at a time. No other document is kept. */
function assetsById(paths: readonly { readonly folder: string; readonly path: string }[], ids: ReadonlySet<string>): Map<string, Asset> {
  const found = new Map<string, Asset>();
  const take = (path: string): void => {
    const asset = readAsset(path);
    if (ids.has(asset.id) && !found.has(asset.id)) found.set(asset.id, asset);
  };
  for (const entry of paths) if (ids.has(entry.folder)) take(entry.path);
  for (const entry of paths) if (found.size < ids.size && !ids.has(entry.folder)) take(entry.path);
  return found;
}

/** 🔀️ The ids of the assets the unavailable representations of an asset name as alternatives: the only other documents its validation reads. */
const alternativeAssets = (asset: Asset): string[] => Object.values(asset.representations).flatMap((rep) => (rep?.status === "unavailable" ? rep.alternatives.flatMap((alternative) => (alternative.kind === "asset" ? [alternative.asset] : [])) : []));

/** 🎭️ The findings of the style registry: every style of the style ids has a document, and every document is valid. */
function registryIssues(styles: readonly LoadedStyle[]): Issue[] {
  const missing = STYLE_IDS.filter((id) => !styles.some((loaded) => loaded.style.id === id)).map((id): Issue => ({ path: `🎭️styles/${id}`, code: "style-unknown", message: { en: `The style registry has no document for "${id}".`, de: `Das Stilregister hat kein Dokument für "${id}".` } }));
  return [...missing, ...styles.flatMap((loaded) => validateStyle(loaded.style, loaded.folder).map((issue): Issue => ({ ...issue, path: `🎭️styles/${loaded.folder}/${issue.path}` })))];
}

/** 🖼️ The findings of every rendition file of an asset folder against its asset and the style registry. */
async function renditionIssues(root: string, categoryFolder: string, asset: Asset, styles: readonly LoadedStyle[]): Promise<Issue[]> {
  const out: Issue[] = [];
  for (const id of (await availableStyles(categoryFolder, asset.id, root)).filter((style) => style !== "realistic")) {
    const style = styles.find((loaded) => loaded.style.id === id)?.style;
    const document = await readRendition(categoryFolder, asset.id, id, root);
    const at = `${asset.id}/🎭️styles/${id}`;
    if (style === undefined || document === null) out.push({ path: at, code: "style-unknown", message: { en: `The style registry has no document for "${id}".`, de: `Das Stilregister hat kein Dokument für "${id}".` } });
    else for (const issue of validateRendition(asset, style, document.rendition)) out.push({ ...issue, path: `${at}/${issue.path}` });
  }
  return out;
}

if (import.meta.main) {
  const { values } = parseArgs({ options: { file: { type: "string" }, asset: { type: "string" }, category: { type: "string" }, catalog: { type: "string" }, samples: { type: "string", default: "9" }, profile: { type: "string" }, "no-physics": { type: "boolean", default: false }, volumes: { type: "boolean", default: false }, moments: { type: "string" }, "volume-rules": { type: "string" }, quiet: { type: "boolean", default: false } } });
  const profile = values.profile === undefined ? DEFAULT_PRINT_PROFILE : (PRINT_PROFILES.profiles.find((candidate) => candidate.id === values.profile) ?? (() => { throw new Error(`unknown profile "${values.profile}"`); })());
  const root = values.catalog ? resolve(values.catalog) : DEFAULT_CATALOG_ROOT;
  const environments = values.file ? undefined : new Set(((await loadEnvironments(root))?.presets ?? []).map((preset) => preset.id));
  const picked = (asset: Asset): boolean => (!values.asset || asset.id === values.asset) && (!values.category || asset.category === values.category);
  let failed = 0;
  const check = (asset: Asset, index: number, count: number, known: ReadonlyMap<string, Asset>): void => {
    const report = checkAssetDetailed(asset, { samples: Number(values.samples), profile, assets: known, ...(environments === undefined ? {} : { environments }), physics: !values["no-physics"], ...(values.moments === "report" || values.moments === "gate" ? { moments: values.moments } : {}), ...(values.volumes || values["volume-rules"] !== undefined ? { volumes: values["volume-rules"] === undefined ? VOLUME_RULES : (values["volume-rules"].split(",").map((name) => (name.startsWith("volumes-") ? name : `volumes-${name}`)) as VolumeRule[]) } : {}) });
    failed += report.problems.length ? 1 : 0;
    console.log(`${report.problems.length ? "✗" : "✓"} ${asset.id} (${index + 1}/${count})${values.quiet ? "" : report.lines.map((line) => `\n  ${line}`).join("")}${report.problems.length ? `\n  ${report.problems.slice(0, 30).join("\n  ")}` : ""}`);
  };
  const none = (): void => {
    console.log("✗ no asset selected");
    failed = 1;
  };
  if (values.file) {
    const asset = readAsset(resolve(values.file));
    if (picked(asset)) check(asset, 0, 1, new Map([[asset.id, asset]]));
    else none();
  } else if (values.asset || values.category) {
    const styles = await loadStyles(root);
    const paths = await assetPathsFromFiles(root);
    const ids = values.asset ? [...assetsById(paths, new Set([values.asset])).values()].filter(picked).map((asset) => asset.id) : paths.flatMap((entry) => [readAsset(entry.path)].filter(picked).map((asset) => asset.id));
    if (ids.length === 0) none();
    for (const [index, id] of ids.entries()) {
      const asset = assetsById(paths, new Set([id])).get(id)!;
      check(asset, index, ids.length, new Map<string, Asset>([...assetsById(paths, new Set(alternativeAssets(asset).filter((other) => other !== id))), [id, asset]]));
      const folder = paths.find((entry) => entry.folder === id)!.categoryFolder;
      const problems = await renditionIssues(root, folder, asset, styles);
      failed += problems.length ? 1 : 0;
      if (problems.length) console.log(`  ✗ styles of ${id}\n  ${problems.slice(0, 30).map((issue) => `${issue.code} ${issue.path}: ${issue.message.en}`).join("\n  ")}`);
    }
  } else {
    const catalog = await loadCatalogFromFiles(root);
    if (catalog.assets.length === 0) none();
    const known = new Map(catalog.assets.map((asset) => [asset.id, asset] as const));
    const styles = await loadStyles(root);
    const issues = [...validateManifest(catalog.manifest, catalog.assets, await availableStylesByAsset(root))];
    issues.push(...registryIssues(styles));
    for (const entry of catalog.loaded) issues.push(...(await renditionIssues(root, entry.categoryFolder, entry.asset, styles)));
    for (const entry of catalog.loaded) {
      const category = catalog.manifest.categories.find((candidate) => candidate.id === entry.asset.category);
      if (entry.folder !== entry.asset.id) issues.push({ path: entry.path, code: "asset-folder", message: { en: `Asset "${entry.asset.id}" lives in folder "${entry.folder}".`, de: `Asset "${entry.asset.id}" liegt im Ordner "${entry.folder}".` } });
      if (category !== undefined && category.folder !== entry.categoryFolder) issues.push({ path: entry.path, code: "category-folder", message: { en: `Asset "${entry.asset.id}" of category "${entry.asset.category}" lives under "${entry.categoryFolder}".`, de: `Asset "${entry.asset.id}" der Kategorie "${entry.asset.category}" liegt unter "${entry.categoryFolder}".` } });
    }
    console.log(`${issues.length ? "✗" : "✓"} manifest${issues.length ? `\n  ${issues.slice(0, 40).map((issue) => `${issue.code} ${issue.path}: ${issue.message.en}`).join("\n  ")}` : ""}`);
    failed += issues.length ? 1 : 0;
    for (const [index, asset] of catalog.assets.entries()) check(asset, index, catalog.assets.length, known);
  }
  process.exitCode = failed ? 1 : 0;
}
