import type {SourceCutProductIdentityV1} from "./📂️paths/📸️source-cut/🟦️.ts";
import {browserProductRootsV1} from "./📂️paths/🟦️.ts";
import { readBuildMode, type BuildMode } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createHash, randomUUID } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { processWatchCanaryV1, type WatchCanaryV1 } from "../../../../🦑️repo/🔨️modules/📚️library/🏗️build/💓️watch-liveness/🟦️.ts";
import { hostGuestContractNoticeV1, hostGuestRebuildNoticeV1 } from "../../🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";
import { componentSourceVerdictNoticeV1, type ComponentSourceVerdictV1 } from "../../🔌️plugin/📦️packages/🦀️rust/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";

export const ACTIVATION_RECEIPT_FILE = "🔣️receipt.json";
export const PLAYGROUND_SESSION_ARTIFACT_KEY = "🎮️playground-session/🟦️.ts";
export const PLAYGROUND_SESSION_OUTPUT_ROOT_ENV = "SEMIO_PLAYGROUND_SESSION_OUTPUT_ROOT";
export const PLAYGROUND_SESSION_VITE_SPECIFIER = "virtual:semio-playground-session";

/** 🎮️ Resolves one semantic session source below an explicit generated-output root. */
export function playgroundSessionOutputPath(outputRoot: string): string {
  return join(outputRoot, ...PLAYGROUND_SESSION_ARTIFACT_KEY.split("/"));
}

/** 🎮️ Resolves one variant source below an explicit staging root. */
export function playgroundSessionStagedOutputPath(stagingRoot: string, variant: string): string {
  return playgroundSessionOutputPath(join(stagingRoot, variant));
}

/** 🎮️ Gives Vite and native tests the same pure virtual-session alias. */
export function playgroundSessionViteAlias(stagingRoot: string, variant: string): { readonly find: string; readonly replacement: string } {
  return { find: PLAYGROUND_SESSION_VITE_SPECIFIER, replacement: playgroundSessionStagedOutputPath(stagingRoot, variant) };
}

export type ActivationArtifact = { readonly pluginId: string; readonly artifactSha256: string; readonly sourceContentSha256?: string };
export type ActivationReceipt = {
  readonly schema: "semio.dev.activation/v1";
  readonly variant: string;
  readonly profile: "prototype" | "release";
  readonly plugins: readonly (ActivationArtifact & { readonly rebuiltAt: number })[];
};

const identity = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const keys = (value: unknown, expected: readonly string[]): value is Record<string, unknown> => value !== null && typeof value === "object" && !Array.isArray(value) && Object.keys(value).sort().join() === [...expected].sort().join();

/** 🧾️ Validates the completed runtime receipt defined by {@link ./🧬️schema/🔣️.json} `#/$defs/DevActivationV1`. */
export function parseActivationReceipt(value: unknown): ActivationReceipt {
  if (!keys(value, ["schema", "variant", "profile", "plugins"]) || value.schema !== "semio.dev.activation/v1" || typeof value.variant !== "string" || !identity.test(value.variant) || !["prototype", "release"].includes(String(value.profile)) || !Array.isArray(value.plugins)) throw new Error("Invalid activation receipt");
  const seen = new Set<string>();
  for (const row of value.plugins) {
    const rowKeys = Object.keys(row as object).sort().join();
    if ((rowKeys !== "artifactSha256,pluginId,rebuiltAt" && rowKeys !== "artifactSha256,pluginId,rebuiltAt,sourceContentSha256") || typeof (row as any).pluginId !== "string" || !identity.test((row as any).pluginId) || typeof (row as any).artifactSha256 !== "string" || !/^[a-f0-9]{64}$/.test((row as any).artifactSha256) || !Number.isSafeInteger((row as any).rebuiltAt) || Number((row as any).rebuiltAt) < 1 || ((row as any).sourceContentSha256 !== undefined && (typeof (row as any).sourceContentSha256 !== "string" || !/^[a-f0-9]{64}$/.test((row as any).sourceContentSha256)))) throw new Error("Invalid activation plugin");
    if (seen.has(row.pluginId)) throw new Error(`Duplicate activation plugin: ${row.pluginId}`);
    seen.add(row.pluginId);
  }
  return value as unknown as ActivationReceipt;
}

/** 🕰️ Keeps warm activations unchanged and advances changed content despite clock rollback. */
export function nextActivationReceipt(variant: string, profile: "prototype" | "release", completed: readonly ActivationArtifact[], previous?: ActivationReceipt, now = Date.now()): ActivationReceipt {
  if (previous) parseActivationReceipt(previous);
  if (previous && (previous.variant !== variant || previous.profile !== profile)) throw new Error("Activation receipt identity mismatch");
  if (!Number.isSafeInteger(now)) throw new Error("Invalid activation clock");
  const prior = new Map(previous?.plugins.map((row) => [row.pluginId, row]));
  const timestamp = Math.max(now, 1, ...[...prior.values()].map((row) => row.rebuiltAt + 1));
  return parseActivationReceipt({ schema: "semio.dev.activation/v1", variant, profile, plugins: [...completed].sort((a, b) => a.pluginId < b.pluginId ? -1 : a.pluginId > b.pluginId ? 1 : 0).map((row) => {
    const previous = prior.get(row.pluginId);
    const same = previous?.artifactSha256 === row.artifactSha256 && previous?.sourceContentSha256 === row.sourceContentSha256;
    const plugin: Record<string, unknown> = { pluginId: row.pluginId, artifactSha256: row.artifactSha256, rebuiltAt: same ? previous!.rebuiltAt : timestamp };
    if (row.sourceContentSha256) plugin.sourceContentSha256 = row.sourceContentSha256;
    return plugin;
  }) });
}

/** 📖️ Reads only explicit activation completion, never the existence or mtime of cached outputs. */
export function readActivationReceipt(directory: string): ActivationReceipt {
  return parseActivationReceipt(JSON.parse(readFileSync(join(directory, ACTIVATION_RECEIPT_FILE), "utf8")));
}

/** 🗂️ Separates each renderer, variant and profile's activation and installations from compiled artifacts. */
export function developmentRuntimeRoot(workspace: string, variant: string, profile: "prototype" | "release", renderer: "react" | "wgpu", sourceCut?: SourceCutProductIdentityV1): string {
  if (!["react", "wgpu"].includes(renderer)) throw new Error("Select a development renderer: react or wgpu");
  parseActivationReceipt({ schema: "semio.dev.activation/v1", variant, profile, plugins: [] });
  const path=join(browserProductRootsV1(workspace,profile,sourceCut).runtime,renderer,variant);if(path.length>224)throw Error("Finite activation runtime path required");return path;
}

/** 🔖️ Keys one component's mutable source state with a bounded digest. */
export function activationSourceFreshnessKey(pluginId: string): string {
  if (!identity.test(pluginId)) throw new Error("Invalid activation component identity");
  return createHash("sha256").update(pluginId).digest("hex").slice(0, 24);
}

/** 🔖️ Keeps mutable source indices outside compiled snapshots and reserves room for staging names. */
export function activationSourceFreshnessDirectory(runtimeRoot: string, pluginId: string): string {
  const directory = join(runtimeRoot, "🔖️", activationSourceFreshnessKey(pluginId));
  if (directory.length + 64 > 256) throw new Error("Activation source-state path exceeds the repository path limit");
  return directory;
}

/** 📦️ Describes canonical selected-mode browser modules without any physical custody. */
export function builtPluginModulesRootIn(workspace:string,mode:BuildMode,sourceCut?:SourceCutProductIdentityV1):string{return browserProductRootsV1(workspace,mode,sourceCut).modules;}

/** 🎮️ Describes selected-mode session publications without granting their bytes. */
export function playgroundSessionsRootV1(workspace:string,mode:BuildMode,sourceCut?:SourceCutProductIdentityV1):string{return browserProductRootsV1(workspace,mode,sourceCut).sessions;}

/** 📬️ Atomically announces completed preparation without rewriting a warm receipt. */
export function publishActivationReceipt(directory: string, receipt: ActivationReceipt): boolean {
  const text = JSON.stringify(parseActivationReceipt(receipt)) + "\n", destination = join(directory, ACTIVATION_RECEIPT_FILE);
  if (existsSync(destination)) {
    if (lstatSync(destination).isSymbolicLink()) throw new Error("Invalid activation receipt path");
    const previous = readActivationReceipt(directory);
    if (previous.variant !== receipt.variant || previous.profile !== receipt.profile) throw new Error("Activation receipt identity mismatch");
    if (JSON.stringify(previous) + "\n" === text) return false;
  }
  mkdirSync(directory, { recursive: true });
  const temporary = join(directory, `.receipt-${randomUUID()}.stage`);
  try { writeFileSync(temporary, text, { flag: "wx" }); renameSync(temporary, destination); }
  finally { rmSync(temporary, { force: true }); }
  return true;
}

/** 👀️ Observes atomic completion receipts and owns its filesystem subscription. */
export function observeActivationReceipts(directory: string, listener: (receipt: ActivationReceipt) => void, onError: (error: unknown) => void, canary: WatchCanaryV1 = processWatchCanaryV1): { snapshot: () => ActivationReceipt; close: () => void } {
  let current: ActivationReceipt, serialized: string | undefined, closed = false;
  const refresh = (): void => {
    if (closed) return;
    const next = readActivationReceipt(directory), text = JSON.stringify(next);
    if (serialized === text) return;
    current = next;
    serialized = text;
    listener(next);
  };
  const watcher = canary.watch(directory, {}, () => {
    try { refresh(); } catch (error) { onError(error); }
  }, { resubscribed: refresh });
  watcher.on("error", onError);
  const close = (): void => { if (!closed) { closed = true; watcher.close(); } };
  try { refresh(); } catch (error) { close(); throw error; }
  return { snapshot: () => current, close };
}

//#region 🩺️HealthySet
/** 🩺️ What one session component's staged module directory actually holds, as read off disk by the
 * caller — kept a plain record so the rule below is pure and a fixture can drive every outcome. */
export type PreparedComponentFacts = Readonly<{
  pluginId: string;
  /** 🧱️ `false` when the component's own `component`/`materialize` never produced a module directory at
   * all — the shape a crate that failed to compile leaves behind. */
  directoryPresent: boolean;
  /** 🔣️ `pluginId` the staged `🔣️.json` names, `undefined` when that descriptor is absent or unreadable. */
  descriptorPluginId?: string;
  bridgePresent: boolean;
  artifactMarkerPresent: boolean;
  /** 🌳️ The staged receipt and source list judged against the live tree; absent when no directory was read.
   * @see ../../🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🧬️schema/🔣️.json */
  sourceVerdict?: ComponentSourceVerdictV1;
}>;

/** 🩺️ One component's prepared-staging verdict. `unstaged` and `incomplete` are different facts: the
 * first means nothing was produced, the second means something was produced and does not hold together.
 * `stale` is a module built from sources that changed since, `incompatible` one built against other host-guest contract sources than the host now runs (served, it boots into a refused turn), `unattested` one nothing binds to its sources. */
export type PreparedComponentVerdict = Readonly<{
  pluginId: string;
  kind: "prepared" | "unstaged" | "incomplete" | "incompatible" | "stale" | "unattested";
  detail?: string;
}>;

/** 🩺️ Decides one staged component's prepared-ness from already-collected facts — pure, so the
 * preparation pass and the activation receipt share ONE rule. Precedence is most-fundamental-first:
 * nothing staged beats a descriptor naming a different plugin, which beats a missing bridge or
 * Semio artifact marker, which beats sources that moved on since the build or are not attested at all.
 * `environment` chooses the language of a source refusal (both when it chooses none) and, through
 * {@link STALE_COMPONENT_POLICY_ENV}, whether a `stale` module is served with its notice kept as `detail`
 * (a build pinned to an admitted source snapshot on a live shared tree) instead of being refused. A `stale` module whose changed sources include host-guest contract sources is `incompatible` under every policy.
 * @see ../../🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🧬️schema/🔣️.json */
export function preparedComponentVerdict(facts: PreparedComponentFacts, environment: Readonly<Record<string, string | undefined>> = process.env): PreparedComponentVerdict {
  if (!facts.directoryPresent) return { pluginId: facts.pluginId, kind: "unstaged", detail: "no staged module directory" };
  if (facts.descriptorPluginId === undefined) return { pluginId: facts.pluginId, kind: "incomplete", detail: "no readable 🔣️.json descriptor" };
  if (facts.descriptorPluginId !== facts.pluginId) return { pluginId: facts.pluginId, kind: "incomplete", detail: `descriptor names ${facts.descriptorPluginId}` };
  if (!facts.bridgePresent) return { pluginId: facts.pluginId, kind: "incomplete", detail: "no module bridge" };
  if (!facts.artifactMarkerPresent) return { pluginId: facts.pluginId, kind: "incomplete", detail: "no .semio-artifact.json marker" };
  const source = facts.sourceVerdict ?? { kind: "unattested", reason: "receipt-missing" };
  if (source.kind === "stale" && source.contractChangedCount > 0) return { pluginId: facts.pluginId, kind: "incompatible", detail: hostGuestContractNoticeV1(source.contractChangedCount, source.contractChanged[0]!, environment) };
  if (source.kind === "stale" && staleComponentPolicyV1(environment) === "serve") return { pluginId: facts.pluginId, kind: "prepared", detail: componentSourceVerdictNoticeV1(source, environment) };
  if (source.kind !== "current") return { pluginId: facts.pluginId, kind: source.kind, detail: componentSourceVerdictNoticeV1(source, environment) };
  return { pluginId: facts.pluginId, kind: "prepared" };
}

/** 🕰️ Environment variable choosing what activation does with a module built from sources that moved on since its build: `refuse` or `serve`. */
export const STALE_COMPONENT_POLICY_ENV = "SEMIO_DEV_STALE_COMPONENT_POLICY";

/** 🧯️ Reads {@link STALE_COMPONENT_POLICY_ENV}; absent means `refuse`, any other value than `refuse` or `serve` is refused. */
export function staleComponentPolicyV1(environment: Readonly<Record<string, string | undefined>>): "refuse" | "serve" {
  const value = environment[STALE_COMPONENT_POLICY_ENV] ?? "refuse";
  if (value !== "refuse" && value !== "serve") throw new Error(`${STALE_COMPONENT_POLICY_ENV} must be refuse or serve, got ${value}`);
  return value;
}

/** 🩺️ The HEALTHY SET rule for a multi-plugin host: one component that failed to build is a missing
 * component, not a broken product. `s` fans its build closure out to the entire registered catalog, so an
 * all-or-nothing preparation makes the whole hub un-bootable whenever any single one of ~60 crates is
 * red — which is exactly how every cold `dev s` attempt before ticket 26/09/18 ended (`🧱️block`).
 *
 * The exclusion is explicit and principled rather than a swallowed error: every excluded component is
 * NAMED with its verdict, it is dropped from the activation receipt (so the serve-start freshness pass
 * reports it `unactivated` and the shell's own per-plugin install isolation refuses it at open time
 * instead of pretending it is there), and the two components that genuinely cannot be missing still
 * refuse the boot — the variant's OWN host plugin, and the degenerate case where nothing prepared at
 * all. Anything else is reported and excluded. */
export function healthyPreparedComponents(verdicts: readonly PreparedComponentVerdict[], hostPluginId: string): {
  readonly prepared: readonly string[];
  readonly excluded: readonly PreparedComponentVerdict[];
  readonly refusal?: string;
} {
  const prepared = verdicts.filter((row) => row.kind === "prepared").map((row) => row.pluginId);
  const excluded = verdicts.filter((row) => row.kind !== "prepared");
  const host = excluded.find((row) => row.pluginId === hostPluginId);
  if (host) return { prepared, excluded, refusal: `Host component ${hostPluginId} is ${host.kind}${host.detail ? ` — ${host.detail}` : ""}` };
  if (prepared.length === 0) return { prepared, excluded, refusal: `No component of ${verdicts.length} prepared` };
  return { prepared, excluded };
}

/** 📣️ Renders one `[excluded]` line per component the healthy set drops, each ending in the exact
 * command that would bring it back — a component silently missing from a 60-plugin hub is unreadable.
 * Same line shape as {@link stagedModuleReportLines} so one boot capture reads as one report. */
export function preparedComponentReportLines(excluded: readonly PreparedComponentVerdict[], command: string): readonly string[] {
  return excluded.map((row) => `[excluded] ${row.pluginId}: ${row.kind}${row.detail ? ` — ${row.detail}` : ""} — run: ${command}`);
}

/** 🔁️ The one notice a `serve` run prints for a component that is `incompatible` (not merely stale): it names the component and the first changed host-guest contract file and says a rebuild is required, in every language the protocol chooses. `undefined` under `refuse` and for any other verdict, a plain `stale` module included, since `serve` serves those. */
export function incompatibleServeNoticeV1(facts: PreparedComponentFacts, environment: Readonly<Record<string, string | undefined>> = process.env): string | undefined {
  const source = facts.sourceVerdict;
  if (source?.kind !== "stale" || source.contractChangedCount === 0 || staleComponentPolicyV1(environment) !== "serve") return undefined;
  if (preparedComponentVerdict(facts, environment).kind !== "incompatible") return undefined;
  return hostGuestRebuildNoticeV1(facts.pluginId, source.contractChanged[0]!, environment);
}
//#endregion 🩺️HealthySet

//#region 🔖️StagedModuleFreshness
export type StagedModuleFacts = Readonly<{
  pluginId: string;
  role: "plugin" | "extension";
  /** 🧾️ `true` for a lane governed by an activation receipt, `false` for one that
   * reads the staging root directly without a receipt — the receipt-derived
   * verdicts are simply not askable there, and inventing an empty receipt would report every extension
   * as unpublished. */
  activationTracked: boolean;
  stagedAtMs?: number;
  newestSourceMs?: number;
  newestSourcePath?: string;
  /** 🔖️ SHA-256 of the plugin-owner source tree (plugin paths only — framework changes never enter). */
  sourceContentSha256?: string;
  /** 🔖️ Source content hash recorded when the staged module / receipt row was published. */
  stagedSourceContentSha256?: string;
  receiptArtifactSha256?: string;
  installedPackageHash?: string;
}>;

export type StagedModuleVerdict = Readonly<{
  pluginId: string;
  kind: "fresh" | "unstaged" | "unactivated" | "unpublished" | "source-changed";
  detail?: string;
}>;

/** 🕰️ Formats an epoch millisecond for a `[stale]` line — UTC ISO so two machines print the same text. */
function stagedInstant(value: number): string {
  return new Date(Math.round(value)).toISOString();
}

/** 🔎️ Decides one staged component's freshness from already-collected facts — pure, so the serve-start
 * pass and the activation-receipt watcher share ONE rule and a fixture can drive every outcome.
 * Precedence is most-fundamental-first: nothing staged beats no receipt row, which beats an extension
 * that was materialized but never published, which beats a plugin-owner content-hash mismatch.
 * Mtime never decides freshness (framework clocks and restages would false-stale). */
export function stagedModuleVerdict(facts: StagedModuleFacts): StagedModuleVerdict {
  if (facts.stagedAtMs === undefined) return { pluginId: facts.pluginId, kind: "unstaged", detail: "no staged module directory" };
  if (facts.activationTracked) {
    if (facts.receiptArtifactSha256 === undefined) return { pluginId: facts.pluginId, kind: "unactivated", detail: `staged ${stagedInstant(facts.stagedAtMs)} but absent from the activation receipt` };
    if (facts.role === "extension" && facts.installedPackageHash !== facts.receiptArtifactSha256) {
      return { pluginId: facts.pluginId, kind: "unpublished", detail: `installed ${facts.installedPackageHash ?? "(nothing)"} ≠ activated ${facts.receiptArtifactSha256}` };
    }
  }
  if (facts.sourceContentSha256 && facts.stagedSourceContentSha256) {
    if (facts.sourceContentSha256 !== facts.stagedSourceContentSha256) {
      return { pluginId: facts.pluginId, kind: "source-changed", detail: `source ${facts.sourceContentSha256.slice(0, 12)}… ≠ staged ${facts.stagedSourceContentSha256.slice(0, 12)}…` };
    }
  }
  return { pluginId: facts.pluginId, kind: "fresh" };
}

/** 📣️ Renders one `[stale]` line per non-fresh component, each ending in the exact command that fixes
 * it — a served module that is behind its own crate must never be a silent no-op. */
export function stagedModuleReportLines(verdicts: readonly StagedModuleVerdict[], command: string): readonly string[] {
  return verdicts.filter((row) => row.kind !== "fresh").map((row) => `[stale] ${row.pluginId}: ${row.kind}${row.detail ? ` — ${row.detail}` : ""} — run: ${command}`);
}

//#endregion 🔖️StagedModuleFreshness
