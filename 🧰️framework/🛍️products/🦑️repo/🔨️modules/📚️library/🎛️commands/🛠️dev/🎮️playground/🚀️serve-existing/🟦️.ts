import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { HOST_GUEST_CONTRACT_MAXIMUM_SUBJECTS } from "../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";

export type NativeServeExistingFactsV1 = Readonly<{
  policy: "refuse" | "serve";
  catalog: "current" | "stale" | "missing";
  session: "retained" | "missing";
  models: readonly Readonly<{ pluginId: string; state: "absent" | "incomplete" | "current" | "stale" | "unattested" }>[];
  renderer: "published" | "absent";
  pair: NativeServeExistingPairV1;
}>;

export type NativeServeExistingPairV1 = Readonly<{ state: "matched" | "incompatible" | "unattested"; subjects: readonly string[] }>;

export type NativeServeExistingPairEvidenceV1 = Readonly<{ renderer: string | null; models: readonly Readonly<{ pluginId: string; digest: string | null }>[] }>;

export type NativeServeExistingRefusalCodeV1 = keyof typeof schema.$defs.Protocol.const.refusals;

export type NativeServeExistingVerdictV1 =
  | Readonly<{ kind: "launch"; warnings: readonly string[] }>
  | Readonly<{ kind: "refused"; code: NativeServeExistingRefusalCodeV1; subjects: readonly string[] }>;

/** 🚀️ Typed refusal of the launch-only native route: names what is missing or unattested instead of rebuilding it.
 * @see ./🧬️schema/🔣️.json */
export class NativeServeExistingRefusalV1 extends Error {
  readonly code: NativeServeExistingRefusalCodeV1;
  readonly subjects: readonly string[];
  constructor(code: NativeServeExistingRefusalCodeV1, subjects: readonly string[] = []) {
    super(`--serve-existing refused (${code}): ${schema.$defs.Protocol.const.refusals[code]}${subjects.length ? ` [${subjects.join(", ")}]` : ""}`); this.code=code;this.subjects=subjects;
    this.name = "NativeServeExistingRefusalV1";
  }
}

/** 🚀️ Decides from already-collected facts whether the last published native model and renderer can launch without any build; the stale rule is the build route's own policy.
 * @see ./🧬️schema/🔣️.json */
export function planNativeServeExistingV1(facts: NativeServeExistingFactsV1): NativeServeExistingVerdictV1 {
  const refused = (code: NativeServeExistingRefusalCodeV1, subjects: readonly string[] = []): NativeServeExistingVerdictV1 => ({ kind: "refused", code, subjects });
  const ids = (...states: readonly string[]) => facts.models.filter(model => states.includes(model.state)).map(model => model.pluginId);
  const stale = ids("stale");
  if (facts.catalog === "missing") return refused("catalog-missing");
  if (facts.catalog === "stale" && facts.policy === "refuse") return refused("catalog-stale");
  if (facts.session === "missing") return refused("session-missing");
  if (ids("absent", "incomplete").length) return refused("model-missing", ids("absent", "incomplete"));
  if (ids("unattested").length) return refused("model-unattested", ids("unattested"));
  if (stale.length && facts.policy === "refuse") return refused("model-stale", stale);
  if (facts.renderer === "absent") return refused("renderer-missing");
  if (facts.pair.state === "unattested") return refused("pair-unattested", facts.pair.subjects);
  if (facts.pair.state === "incompatible") return refused("pair-incompatible", facts.pair.subjects);
  return { kind: "launch", warnings: [...(facts.catalog === "stale" ? ["catalog"] : []), ...stale] };
}

/** 🚀️ Throws the typed refusal for a refused verdict and returns the launch warnings otherwise. */
export function requireNativeServeExistingV1(verdict: NativeServeExistingVerdictV1): readonly string[] {
  if (verdict.kind === "refused") throw new NativeServeExistingRefusalV1(verdict.code, verdict.subjects);
  return verdict.warnings;
}

/** 🤝️ Judges a pair by exact equality of the host-guest contract identities the renderer and every retained model recorded at publication: a differing digest is incompatible, an absent one unattested, and a mismatch outranks an absence.
 * @see ./🧬️schema/🔣️.json */
export function judgeNativeServeExistingPairV1(evidence: NativeServeExistingPairEvidenceV1): NativeServeExistingPairV1 {
  const cap = (subjects: readonly string[]) => [...subjects].sort().slice(0, HOST_GUEST_CONTRACT_MAXIMUM_SUBJECTS);
  const split = evidence.renderer === null ? [] : evidence.models.filter(model => model.digest !== null && model.digest !== evidence.renderer).map(model => model.pluginId);
  if (split.length) return { state: "incompatible", subjects: cap(split) };
  const absent = [...evidence.renderer === null ? ["renderer"] : [], ...evidence.models.filter(model => model.digest === null).map(model => model.pluginId)];
  return absent.length || !evidence.models.length ? { state: "unattested", subjects: cap(absent) } : { state: "matched", subjects: [] };
}
