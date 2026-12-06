/** 🧱️ Trusted catalog release phases: the Hub build and one phase per selected package, each keyed by its source closure and by the receipts of
 * the packages whose published codecs it consumes; the candidate qualification and the compare-and-swap stay behind them, unchanged.
 * @see ../🧬️schema/🔣️.json
 * @see ../../🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts
 */
import { createHash } from "node:crypto";
import { lstatSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { canonicalPhaseJsonV1, type PhaseDeclarationV1 } from "../🟦️.ts";
import retainedSchema from "./🧬️schema/🔣️.json" with {type:"json"};

export const CATALOG_HUB_PHASE_V1 = "hub";
export const catalogPackagePhaseV1 = (pluginId: string): string => `component:${pluginId}`;
const sha256 = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");

export type CatalogFileWitnessV1 = Readonly<{ path: string; sha256: string; byteLength: number }>;
export type CatalogPackageStateV1 = Readonly<{ schema: "semio.hub.catalog-package-state/v1"; pluginId: string; parts: Readonly<Record<string, unknown>>; files: readonly CatalogFileWitnessV1[] }>;
export type CatalogPackagePhaseV1 = Readonly<{ pluginId: string; dependencies: readonly string[]; inputHashes: readonly string[]; features: readonly string[]; run(prerequisites: ReadonlyMap<string, CatalogPackageStateV1>): Promise<CatalogPackageStateV1>; verify(state: CatalogPackageStateV1): Promise<"missing-output" | "output-witness-mismatch" | null> }>;
export type CatalogCommonKeyV1 = Readonly<{ recipe: string; lockfileSha256: string; toolchain: string; target: string }>;

/** 🧊️ The frozen resume identity of one selection: the ordered package ids and their open-document flags, not any source byte. */
export function catalogGenerationIdV1(selection: readonly Readonly<{ pluginId: string; cargoPackage: string; componentPackageId: string; outputName: string; linkedCodecRegistry: string | null; opensDocuments: boolean }>[]): string {
  return sha256(canonicalPhaseJsonV1({ schema: "semio.hub.catalog-generation/v1", selection }));
}

/** 🔏️ Separates retained phase storage by the issued cut and all scoped runtime inputs. */
export function catalogRetainedGenerationIdV1(selection:Parameters<typeof catalogGenerationIdV1>[0],assets:Readonly<{sourceDigest:string;fontSha256:string;shimSha256:string;nativeSha256:string;nativeObservationSha256:string}>,hostSha256:string):string{
  const keys=retainedSchema.properties.assets.required;if(!assets||Object.keys(assets).sort().join(",")!==[...keys].sort().join(",")||![...Object.values(assets),hostSha256].every(value=>typeof value==="string"&&/^[a-f0-9]{64}$/u.test(value)))throw Error("Exact retained catalog phase inputs required");
  return sha256(canonicalPhaseJsonV1({schema:"semio.hub.retained-catalog-generation/v1",selection,assets,hostSha256}));
}

/** 📦️ Encodes one package state canonically; the same bytes are witnessed by the phase receipt. */
export function encodeCatalogPackageStateV1(state: CatalogPackageStateV1): Uint8Array {
  return new TextEncoder().encode(canonicalPhaseJsonV1(state));
}

/** 📦️ Decodes and shape-checks one package state. */
export function decodeCatalogPackageStateV1(bytes: Uint8Array): CatalogPackageStateV1 {
  const value = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  const files = value?.files;
  if (value?.schema !== "semio.hub.catalog-package-state/v1" || typeof value.pluginId !== "string" || !value.parts || typeof value.parts !== "object" || !Array.isArray(files) || Object.keys(value).sort().join(",") !== "files,parts,pluginId,schema") throw new Error("exact catalog package state required");
  for (const file of files) if (typeof file?.path !== "string" || file.path.startsWith("/") || file.path.split("/").includes("..") || !/^[a-f0-9]{64}$/u.test(file.sha256) || !Number.isSafeInteger(file.byteLength)) throw new Error("exact catalog package file witness required");
  return Object.freeze(value);
}

/** 🔍️ Re-hashes every staged file a package state names below the stage root. */
export function verifyCatalogPackageFilesV1(stageRoot: string, state: CatalogPackageStateV1): "missing-output" | "output-witness-mismatch" | null {
  for (const file of state.files) {
    let bytes: Buffer;
    try { if (!lstatSync(join(stageRoot, file.path)).isFile()) return "missing-output"; bytes = readFileSync(join(stageRoot, file.path)); } catch { return "missing-output"; }
    if (bytes.byteLength !== file.byteLength || sha256(bytes) !== file.sha256) return "output-witness-mismatch";
  }
  return null;
}

/** 🧾️ Witnesses staged files relative to the stage root, in byte order. */
export function witnessCatalogFilesV1(stageRoot: string, paths: readonly string[]): readonly CatalogFileWitnessV1[] {
  return [...new Set(paths)].sort((left, right) => Buffer.compare(Buffer.from(left), Buffer.from(right))).map(path => { const bytes = readFileSync(join(stageRoot, path)); return { path, sha256: sha256(bytes), byteLength: bytes.byteLength }; });
}

/** 🕸️ Declares the package phases in selection order; a package needs exactly the selected packages it depends on, which must precede it. */
export function catalogPhaseDeclarationsV1(common: CatalogCommonKeyV1, packages: readonly CatalogPackagePhaseV1[], hostSha256: string): readonly PhaseDeclarationV1[] {
  if (!/^[a-f0-9]{64}$/.test(hostSha256)) throw new Error("Exact Host binary digest required");
  const seen = new Set<string>();
  return packages.map(entry => {
    const needs = entry.dependencies.filter(dependency => packages.some(candidate => candidate.pluginId === dependency));
    if (needs.some(dependency => !seen.has(dependency))) throw new Error(`trusted catalog package ${entry.pluginId} is selected before a dependency it consumes`);
    seen.add(entry.pluginId);
    return {
      phase: catalogPackagePhaseV1(entry.pluginId), needs: needs.map(catalogPackagePhaseV1), inputHashes: [...entry.inputHashes, hostSha256], features: entry.features, ...common,
      verify: async output => entry.verify(decodeCatalogPackageStateV1(output)),
      run: async prerequisites => encodeCatalogPackageStateV1(await entry.run(new Map([...prerequisites].map(([phase, bytes]) => [phase.slice("component:".length), decodeCatalogPackageStateV1(bytes)] as const)))),
    };
  });
}
