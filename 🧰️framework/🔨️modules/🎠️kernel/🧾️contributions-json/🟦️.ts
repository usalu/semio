/** 🧾️ The contributions JSON a host pushes to the guest: building it from the loaded manifests, scoping it to an app and resolving the layout of a mode.
 *
 * 🧱️ Child module of `🎠️kernel`; importers import this module directly, and the kernel package entry {@link ../📦️packages/🟦️typescript/🟦️.ts} lists its public names.
 */

import type { PluginManifest, ProgramContributionEntry, NamedLayout, WindowLayout } from "@semio-tech/framework-manifest";


export const CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES = 49_152;
const commandFrameBytes = JSON.stringify(["setContributions", { json: "", unit: 99999, unitCount: 99999 }]).length;
const contributionWireEncoder = new TextEncoder();
export type ContributionRefusal = Readonly<{ pluginId: string; topic: string; bytes: number; capBytes: number }>;

/** 🧩 Finds an app receiver that explicitly accepts contribution delivery units. */
export function appCommandTakesUnitRun(
  app: { readonly commands?: readonly { readonly id: string; readonly args?: readonly { readonly id: string }[] }[] },
  commandId: string,
): boolean {
  return app.commands?.find(command => command.id === commandId)?.args?.some(arg => arg.id === "unitCount") ?? false;
}

/** ✂️ Keeps whole contribution entries in order and prices each unit as a UTF-8 command. */
export function splitContributionsPack(json: string, capBytes = CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES) {
  const values: unknown = JSON.parse(json);
  if (!Array.isArray(values)) throw new TypeError("Contribution pack must be an array");
  const unitEnvelope = commandFrameBytes + 2;
  const units: string[] = [], refused: ContributionRefusal[] = [];
  let entries: string[] = [], bytes = unitEnvelope;
  const emit = () => {
    units.push(`[${entries.join(",")}]`);
    entries = [];
    bytes = unitEnvelope;
  };
  for (const value of values) {
    const entry = JSON.stringify(value);
    const entryBytes = contributionWireEncoder.encode(JSON.stringify(entry)).byteLength - 2;
    if (unitEnvelope + entryBytes > capBytes) {
      refused.push({ pluginId: value?.pluginId ?? "", topic: value?.topicContribution?.topic ?? "", bytes: unitEnvelope + entryBytes, capBytes });
      continue;
    }
    if (bytes + Number(entries.length > 0) + entryBytes > capBytes) emit();
    bytes += Number(entries.length > 0) + entryBytes;
    entries.push(entry);
  }
  if (entries.length > 0) emit();
  if (units.length > 99999) throw new RangeError("Contribution pack exceeds the maximum number of delivery units");
  return { units, refused };
}

/** 🗣️ Names the extension whose contribution exceeded the receiver's command budget. */
export function contributionRefusalNotice(refusal: ContributionRefusal, locale: "en" | "de"): string {
  const plugin = JSON.stringify(refusal.pluginId);
  return locale === "de"
    ? `Der Beitrag von ${plugin} benötigt ${refusal.bytes} Bytes. Das Limit beträgt ${refusal.capBytes} Bytes.`
    : `The contribution from ${plugin} needs ${refusal.bytes} bytes. The limit is ${refusal.capBytes} bytes.`;
}

export const PROGRAM_CONTRIBUTIONS_INSTALLED_EVENT_V1 = "semio.program-contributions-installed-v1";

export type ProgramContributionsInstalledV1 = {
  readonly receiver: { readonly pluginId: string; readonly appId: string; readonly instanceId: number };
  readonly json: string;
};

export function publishProgramContributionsInstalledV1(target: EventTarget, detail: ProgramContributionsInstalledV1): void {
  target.dispatchEvent(new CustomEvent<ProgramContributionsInstalledV1>(PROGRAM_CONTRIBUTIONS_INSTALLED_EVENT_V1, { detail }));
}

export function subscribeProgramContributionsInstalledV1(target: EventTarget, listener: (detail: ProgramContributionsInstalledV1) => void): () => void {
  const receive = (event: Event) => listener((event as CustomEvent<ProgramContributionsInstalledV1>).detail);
  target.addEventListener(PROGRAM_CONTRIBUTIONS_INSTALLED_EVENT_V1, receive);
  return () => target.removeEventListener(PROGRAM_CONTRIBUTIONS_INSTALLED_EVENT_V1, receive);
}

// #region 🎠️Kernel
export function buildContributionsJson(loaded: ReadonlyArray<{ readonly pluginId: string; readonly manifest: PluginManifest }>): string {
  const entries: ProgramContributionEntry[] = [];
  for (const entry of loaded) {
    for (const topicContribution of entry.manifest.topicContributions ?? []) {
      entries.push({ pluginId: entry.pluginId, topicContribution });
    }
  }
  return JSON.stringify(entries);
}

/**
 * ✂️ Host→guest contributions cut to exactly the topics the receiver consumes, plus its own.
 *
 * ⚖️ `consumedTopics` is the receiver's `consumes` row in the plugin registry — the one authority for
 * what a plugin acts on — and an empty set forwards NO foreign contribution: passing every pack put
 * `gis`'s 196 400-byte `stdio.artifact-catalog.v1` (a topic no plugin consumes) into all four
 * demonstrator apps and blew their wire admission (measured 2026-09-16: 226 310-byte pack).
 *
 * 🧩️ A consumed topic crosses WHOLE. A palette can only offer an extension the push carried, so the
 * operator-reachability cut this replaces offered a document only the extensions it already used
 * (measured 2026-09-27: a fresh flow document could never gain a brep node, its catalogue's extension
 * group stayed empty), and made the pack depend on a guest document read the push had to await.
 */
export function scopeContributionsJson(
  loaded: ReadonlyArray<{ readonly pluginId: string; readonly manifest: Pick<PluginManifest, "topicContributions"> }>,
  receiverPluginId: string,
  consumedTopics: readonly string[],
): string {
  const consumed = new Set(consumedTopics);
  const entries: ProgramContributionEntry[] = [];
  for (const entry of loaded) {
    const own = entry.pluginId === receiverPluginId;
    for (const topicContribution of entry.manifest.topicContributions ?? []) {
      if (own || consumed.has(topicContribution.topic)) entries.push({ pluginId: entry.pluginId, topicContribution });
    }
  }
  return JSON.stringify(entries);
}

/**
 * 🎯️ The topics one app's `setContributions` pack is cut to: the `consumes` row of the plugin that OWNS the app, never the composition's union.
 *
 * 🧱️ A composition re-hosts apps exactly as their owners declared them, and each owner's `consumes` row is the authority for what that app acts on (and prices its wire against). Handing every app the composition's union put `flow.extension`'s 555 312-byte pack into the cad, process3d and sourcing apps, whose retained `setContributions` admits `CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES` (49 152) (measured 2026-11-07, ticket 26/08/28/DEMONSTRATOR-END-TO-END-ALL-APPS). The owner is the loaded plugin other than the receiver whose manifest lists the app id; the result never exceeds the receiver's own row, and an app nobody else owns keeps the receiver's row whole.
 */
export function consumedTopicsForApp(
  registry: ReadonlyArray<{ readonly pluginId: string; readonly consumes?: readonly string[] }>,
  loaded: ReadonlyArray<{ readonly pluginId: string; readonly manifest: { readonly apps?: ReadonlyArray<{ readonly id: string }> } }>,
  receiverPluginId: string,
  appId: string | undefined,
): readonly string[] {
  const receiverRow = registry.find((row) => row.pluginId === receiverPluginId)?.consumes ?? [];
  if (appId === undefined) return receiverRow;
  const owner = loaded.find((entry) => entry.pluginId !== receiverPluginId && (entry.manifest.apps ?? []).some((app) => app.id === appId));
  if (owner === undefined) return receiverRow;
  const allowed = new Set(receiverRow);
  return (registry.find((row) => row.pluginId === owner.pluginId)?.consumes ?? []).filter((topic) => allowed.has(topic));
}

export function resolveLayoutForMode(
  app: { readonly defaultLayout?: WindowLayout; readonly namedLayouts?: readonly NamedLayout[]; readonly modes: readonly { readonly id: string; readonly layoutId?: string }[] },
  modeId: string,
): WindowLayout | undefined {
  const mode = app.modes.find((entry) => entry.id === modeId);
  if (mode?.layoutId) {
    const named = app.namedLayouts?.find((entry) => entry.id === mode.layoutId);
    if (named) return named.layout;
  }
  return app.defaultLayout;
}
// #endregion 🎠️Kernel
