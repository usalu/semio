/** 🧮️ Adapter of the generation-digest case: the owned generation naming against an independent pure TypeScript SHA-256.
 *
 * @see ./🥒️.feature
 * @see ../../📋️contract/🟦️.ts
 * @see https://github.com/paulmillr/noble-hashes
 */
import { sha256 } from "@noble/hashes/sha2.js";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { componentModelGenerationV1 } from "../../📋️contract/🟦️.ts";

const VECTORS = "shared://🧮️generation-digest/🔣️.json";
const LENGTH = 24;

type Vectors = {
  readonly generations: Readonly<Record<string, { readonly receipt: string }>>;
  readonly sourceBinding: { readonly receipt: string; readonly sources: string; readonly changedSources: string };
  readonly contractIdentity: string;
};
type Parts = { readonly receipt: Uint8Array; readonly sources: Uint8Array; readonly contract: Uint8Array };

/** 🧫️ The committed vectors. */
function vectors(ctx: AdapterContext): Vectors {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
}

/** 🔤️ Bytes of a text. */
function bytes(text: string): Uint8Array {
  return new TextEncoder().encode(text);
}

/** 🔢️ Lower-case hexadecimal of bytes. */
function hex(value: Uint8Array): string {
  return Array.from(value, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

/** 🧮️ The independent name of a generation. */
function independent(parts: Parts): string {
  const digest = (value: Uint8Array) => hex(sha256(value));
  return hex(sha256(bytes(JSON.stringify([digest(parts.receipt), digest(parts.sources), digest(parts.contract), null, null])))).slice(0, LENGTH);
}

/** 🏷️ The two namings of the same evidence, keyed by the label of the case they answer. */
function names(cases: Readonly<Record<string, Parts>>, name: (parts: Parts) => string): Record<string, string> {
  return Object.fromEntries(Object.entries(cases).map(([label, parts]) => [label, name(parts)]));
}

/** 🧾️ The receipts, each as its own sources and contract. */
function receipts(ctx: AdapterContext): Record<string, Parts> {
  return Object.fromEntries(Object.entries(vectors(ctx).generations).map(([id, generation]) => [id, { receipt: bytes(generation.receipt), sources: bytes(generation.receipt), contract: bytes(generation.receipt) }]));
}

/** 🔗️ The source evidence unchanged and changed. */
function sources(ctx: AdapterContext): Record<string, Parts> {
  const binding = vectors(ctx).sourceBinding, receipt = bytes(binding.receipt), original = bytes(binding.sources);
  return { original: { receipt, sources: original, contract: original }, changed: { receipt, sources: bytes(binding.changedSources), contract: original } };
}

/** 🤝️ The contract identity unchanged and with one digit changed. */
function contracts(ctx: AdapterContext): Record<string, Parts> {
  const document = vectors(ctx), binding = document.sourceBinding, receipt = bytes(binding.receipt), original = bytes(binding.sources);
  return { original: { receipt, sources: original, contract: bytes(document.contractIdentity) }, changed: { receipt, sources: original, contract: bytes(document.contractIdentity.replace("a", "b")) } };
}

/** 📐️ The names and whether two of them differ. */
function projected(cases: Readonly<Record<string, Parts>>, name: (parts: Parts) => string) {
  const named = names(cases, name), values = Object.values(named);
  return { projection: { names: named, distinct: new Set(values).size === values.length } };
}

const owned = (parts: Parts) => componentModelGenerationV1(parts);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "names-equal-independent-digest": { subject: (ctx) => projected(receipts(ctx), owned), oracle: (ctx) => projected(receipts(ctx), independent) },
    "generation-binds-source-evidence": { subject: (ctx) => projected(sources(ctx), owned), oracle: (ctx) => projected(sources(ctx), independent) },
    "generation-binds-contract-identity": { subject: (ctx) => projected(contracts(ctx), owned), oracle: (ctx) => projected(contracts(ctx), independent) },
  },
});
