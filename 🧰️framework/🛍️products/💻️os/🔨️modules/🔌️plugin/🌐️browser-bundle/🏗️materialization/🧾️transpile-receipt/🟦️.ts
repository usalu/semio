import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { stageKeyDigestV1, type StageFileV1, type StageKeyV1 } from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

/** 🧾️ A verified cache observation retained independently of its cache entry. */
export type TranspileObservationV1 = Readonly<{ key: StageKeyV1; digest: string; files: readonly StageFileV1[] }>;

/** 🔗️ The build evidence linking a component and its selected browser cores. */
export type TranspileReceiptV1 = Readonly<{ version: 1; profile: "prototype" | "release"; optimization: "applied" | "omitted"; componentReceiptSha256: string; rawComponentSha256: string; strippedComponentSha256: string; transpile: TranspileObservationV1; optimized: readonly Readonly<{ core: string; observation: TranspileObservationV1 }>[] }>;

/** 🛂️ Admits a receipt only when its cache keys, file rows and optimization links agree. */
export function admitTranspileReceiptV1(value: unknown): TranspileReceiptV1 {
  const errors = validateJsonSchemaSubset(schema.definitions.Receipt, value, schema);
  if (errors.length) throw Error(`Invalid transpile receipt: ${errors.join("; ")}`);
  const receipt = value as TranspileReceiptV1;
  const verify = (observation: TranspileObservationV1, stage: string, version: number) => {
    if (observation.key.stage !== stage || observation.key.schemaVersion !== version || stageKeyDigestV1(observation.key) !== observation.digest) throw Error("Invalid stage key");
    const names = new Set<string>();
    for (const row of observation.files) {
      if (row.path.split("/").some(part => part === "." || part === "..") || names.has(row.path)) throw Error("Invalid stage file rows");
      names.add(row.path);
    }
  };
  verify(receipt.transpile, "transpile", 3);
  if (receipt.transpile.key.inputs.component !== receipt.strippedComponentSha256) throw Error("Invalid stripped component binding");
  const base = receipt.transpile.key.tools.base;
  if (!base || base.includes("/") || base.includes("\\")) throw Error("Invalid component base");
  const cores = receipt.transpile.files.filter(row => row.path.startsWith(`${base}.core`) && row.path.endsWith(".wasm"));
  if (!cores.length) throw Error("Missing transpiled cores");
  const seen = new Set<string>();
  for (const row of receipt.optimized) {
    const source = cores.find(core => core.path === row.core);
    if (!source || seen.has(row.core)) throw Error("Invalid optimized core identity");
    seen.add(row.core);
    verify(row.observation, "optimize", 2);
    if (row.observation.key.inputs.core !== source.sha256 || row.observation.files.length !== 1 || row.observation.files[0]!.path !== "core.wasm") throw Error("Invalid optimization binding");
  }
  if (receipt.optimization === "applied" && receipt.profile !== "release") throw Error("Invalid profile optimization statement");
  if (seen.size !== (receipt.optimization === "applied" ? cores.length : 0)) throw Error("Invalid optimization coverage");
  return receipt;
}

/** 🧩️ Selects the exact core rows that assembly must publish. */
export function selectedTranspileCoresV1(receipt: TranspileReceiptV1): readonly StageFileV1[] {
  const admitted = admitTranspileReceiptV1(receipt), base = admitted.transpile.key.tools.base!;
  return admitted.transpile.files.filter(row => row.path.startsWith(`${base}.core`) && row.path.endsWith(".wasm")).map(row => {
    const optimized = admitted.optimized.find(item => item.core === row.path);
    return optimized ? { ...optimized.observation.files[0]!, path: row.path } : row;
  });
}

/** 🔎️ Requires exactly the selected core names and bytes at publication. */
export function verifyPublishedCoresV1(receipt: TranspileReceiptV1, published: readonly StageFileV1[]): void {
  const selected = selectedTranspileCoresV1(receipt);
  if (published.length !== selected.length) throw Error("Published core coverage differs from receipt");
  const names = new Set<string>();
  for (const row of published) {
    const expected = selected.find(item => item.path === row.path);
    if (names.has(row.path) || !expected || expected.sha256 !== row.sha256 || expected.bytes !== row.bytes) throw Error("Published core differs from receipt");
    names.add(row.path);
  }
}
