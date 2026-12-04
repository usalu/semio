/** ♻️ Resumable release phases: one durable receipt per ordered phase, keyed by every input that can change its output.
 * @see ./🧬️schema/🔣️.json
 * @see ../🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts
 */
import { createHash } from "node:crypto";

export type PhaseKeyInputV1 = Readonly<{ generationId: string; phase: string; inputHashes: readonly string[]; recipe: string; lockfileSha256: string; toolchain: string; target: string; features: readonly string[]; prerequisiteReceiptIds: readonly string[] }>;
export type PhaseWitnessV1 = Readonly<{ sha256: string; byteLength: number }>;
export type PhaseReceiptV1 = Readonly<{ schema: "semio.hub.phase-receipt/v1"; key: PhaseKeyInputV1; keySha256: string; witness: PhaseWitnessV1; receiptId: string }>;
export type PhaseStoreV1 = Readonly<{
  readReceipt(phase: string): Promise<string | null>;
  writeReceipt(phase: string, text: string, output: Uint8Array): Promise<void>;
  readOutput(phase: string): Promise<Uint8Array | null>;
  withLease<T>(work: () => Promise<T>): Promise<T>;
}>;
export type PhaseDeclarationV1 = Readonly<{
  phase: string; needs: readonly string[]; inputHashes: readonly string[]; recipe: string; lockfileSha256: string; toolchain: string; target: string; features: readonly string[];
  verify?(output: Uint8Array): Promise<"missing-output" | "output-witness-mismatch" | null>;
  run(prerequisites: ReadonlyMap<string, Uint8Array>): Promise<Uint8Array>;
}>;
export type PhaseRunControlV1 = Readonly<{ cancelled(): boolean; progress?(phase: string, completed: number, total: number, outcome: "reused" | "rebuilt"): void }>;
export type ResumableRunV1 = Readonly<{ reused: readonly string[]; rebuilt: readonly string[]; rejected: readonly Readonly<{ phase: string; reason: string }>[]; receiptIds: ReadonlyMap<string, string> }>;

const SHA256 = /^[a-f0-9]{64}$/u;
const sha256 = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");

/** 🧾️ Canonical JSON: sorted keys, no whitespace; the Python oracle emits the same bytes. */
export function canonicalPhaseJsonV1(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(canonicalPhaseJsonV1).join(",")}]`;
  if (value && typeof value === "object") return `{${Object.keys(value).sort().map(key => `${JSON.stringify(key)}:${canonicalPhaseJsonV1((value as Record<string, unknown>)[key])}`).join(",")}}`;
  return JSON.stringify(value);
}

/** 🔑️ Hashes the ordered inputs, recipe, lockfile, toolchain, target, features and prerequisite receipt ids of one phase. */
export function phaseKeySha256V1(key: PhaseKeyInputV1): string {
  const strings = [key.generationId, key.phase, key.recipe, key.toolchain, key.target];
  if (strings.some(value => typeof value !== "string" || !value) || !SHA256.test(key.lockfileSha256) || ![...key.inputHashes, ...key.prerequisiteReceiptIds].every(value => SHA256.test(value)) || !key.features.every(value => typeof value === "string")) throw new Error("Exact phase key required");
  return sha256(canonicalPhaseJsonV1({ ...key, features: [...key.features].sort() }));
}

/** 🔏️ Seals one phase output witness under its key and derives the receipt id from the whole body. */
export function sealPhaseReceiptV1(key: PhaseKeyInputV1, output: Uint8Array): PhaseReceiptV1 {
  const body = { schema: "semio.hub.phase-receipt/v1" as const, key, keySha256: phaseKeySha256V1(key), witness: { sha256: sha256(output), byteLength: output.byteLength } };
  return Object.freeze({ ...body, receiptId: sha256(canonicalPhaseJsonV1(body)) });
}

/** 🔍️ Returns the rejection reason of a stored receipt against the expected key and output, or null when valid. */
export function phaseReceiptRejectionV1(text: string | null, expected: PhaseKeyInputV1, output: Uint8Array | null): string | null {
  if (text === null) return "missing-receipt";
  let value: any;
  try { value = JSON.parse(text); } catch { return "corrupt-receipt"; }
  if (!value || value.schema !== "semio.hub.phase-receipt/v1" || !value.key || !value.witness || Object.keys(value).sort().join(",") !== "key,keySha256,receiptId,schema,witness") return "corrupt-receipt";
  try {
    if (value.key.generationId !== expected.generationId) return "mixed-generation";
    const { receiptId, ...body } = value;
    if (sha256(canonicalPhaseJsonV1(body)) !== receiptId || phaseKeySha256V1(value.key) !== value.keySha256) return "corrupt-receipt";
    if (value.keySha256 !== phaseKeySha256V1(expected)) return "stale-key";
  } catch { return "corrupt-receipt"; }
  if (output === null) return "missing-output";
  if (output.byteLength !== value.witness.byteLength || sha256(output) !== value.witness.sha256) return "output-witness-mismatch";
  return null;
}

/** 🚦️ Runs the phases of one dependency graph under the lease. Every phase is judged on its own key, which names only the receipts of its
 * declared `needs`: a valid receipt is reused, a missing, stale or damaged one is rebuilt, and a rebuilt output with a new receipt id
 * invalidates exactly its dependents. `publish` (the unchanged compare-and-swap) runs once, only after every phase holds a valid receipt. */
export async function runResumablePhasesV1(store: PhaseStoreV1, generationId: string, phases: readonly PhaseDeclarationV1[], publish: (receiptIds: ReadonlyMap<string, string>, outputs: ReadonlyMap<string, Uint8Array>) => Promise<void>, control: PhaseRunControlV1 = { cancelled: () => false }): Promise<ResumableRunV1> {
  return store.withLease(async () => {
    const reused: string[] = [], rebuilt: string[] = [], rejected: { phase: string; reason: string }[] = [];
    const ids = new Map<string, string>(), outputs = new Map<string, Uint8Array>();
    for (const [index, declaration] of phases.entries()) {
      if (control.cancelled()) throw new Error("phase run cancelled");
      const missing = declaration.needs.find(need => !ids.has(need));
      if (missing !== undefined || ids.has(declaration.phase)) throw new Error(`phase ${declaration.phase} needs ${missing ?? "a unique name"} before it runs`);
      const key: PhaseKeyInputV1 = { generationId, phase: declaration.phase, inputHashes: declaration.inputHashes, recipe: declaration.recipe, lockfileSha256: declaration.lockfileSha256, toolchain: declaration.toolchain, target: declaration.target, features: [...declaration.features].sort(), prerequisiteReceiptIds: declaration.needs.map(need => ids.get(need)!) };
      const prerequisites = new Map(declaration.needs.map(need => [need, outputs.get(need)!] as const));
      const stored = await store.readReceipt(declaration.phase), stale = stored === null ? null : await store.readOutput(declaration.phase);
      let reason = phaseReceiptRejectionV1(stored, key, stale);
      if (reason === null) reason = await declaration.verify?.(stale!) ?? null;
      if (reason === null) {
        ids.set(declaration.phase, JSON.parse(stored!).receiptId); outputs.set(declaration.phase, stale!); reused.push(declaration.phase);
        control.progress?.(declaration.phase, index + 1, phases.length, "reused");
        continue;
      }
      if (reason !== "missing-receipt") rejected.push({ phase: declaration.phase, reason });
      const output = await declaration.run(prerequisites), receipt = sealPhaseReceiptV1(key, output);
      await store.writeReceipt(declaration.phase, canonicalPhaseJsonV1(receipt), output);
      ids.set(declaration.phase, receipt.receiptId); outputs.set(declaration.phase, output); rebuilt.push(declaration.phase);
      control.progress?.(declaration.phase, index + 1, phases.length, "rebuilt");
    }
    await publish(ids, outputs);
    return Object.freeze({ reused, rebuilt, rejected, receiptIds: ids });
  });
}
