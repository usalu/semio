import { createHash } from "node:crypto";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

export type ScopedPluginRosterV1 = Readonly<{ schema: "semio.playground.scoped-plugin-roster/v1"; variant: string; profile: "prototype" | "release"; revision: string; plugins: readonly Readonly<{ pluginId: string; tags: readonly string[]; dependencies: readonly string[] }>[] }>;

type ScopedInputs = Readonly<{ profile: "prototype" | "release"; session: Readonly<{ variant: string; plugins: readonly Readonly<{ pluginId: string; dependencies: readonly Readonly<{ pluginId: string }>[] }>[] }>; projection: Readonly<{ entries: readonly Readonly<{ pluginId: string; tags?: readonly string[] }>[] }> }>;

/** 🛂️ Checks the closed shape, canonical ordering and metadata revision of a roster. */
export function parseScopedPluginRosterV1(value: unknown): ScopedPluginRosterV1 {
  if (validateJsonSchemaSubset(schema, value).length) throw Error("invalid scoped plugin roster");
  if (new TextEncoder().encode(JSON.stringify(value)).byteLength > schema.definitions.Protocol.const.maximumEncodedBytes) throw Error("scoped plugin roster exceeds transport bound");
  const roster = value as ScopedPluginRosterV1;
  const strictlySorted = (items: readonly string[]) => items.every((item, index) => index === 0 || items[index - 1]! < item);
  if (!strictlySorted(roster.plugins.map(row => row.pluginId)) || roster.plugins.some(row => !strictlySorted(row.tags) || !strictlySorted(row.dependencies))) throw Error("noncanonical scoped plugin roster");
  const plugins = roster.plugins.map(row => ({ pluginId: row.pluginId, tags: row.tags, dependencies: row.dependencies }));
  const revision = createHash("sha256").update(JSON.stringify({ variant: roster.variant, profile: roster.profile, plugins })).digest("hex");
  if (revision !== roster.revision) throw Error("scoped plugin roster revision mismatch");
  return roster;
}

/** 🧾️ Projects only exact session members from the descriptor-derived retained projection. */
export function scopedPluginRosterV1(input: ScopedInputs): ScopedPluginRosterV1 {
  const rows = new Map<string, ScopedInputs["projection"]["entries"][number]>();
  for (const row of input.projection.entries) { if (rows.has(row.pluginId)) throw Error("duplicate projected plugin"); rows.set(row.pluginId, row); }
  const members = new Set<string>();
  const compare = (a: string, b: string) => a < b ? -1 : a > b ? 1 : 0;
  const plugins = input.session.plugins.map(member => {
    if (members.has(member.pluginId)) throw Error("duplicate session plugin");
    members.add(member.pluginId);
    const source = rows.get(member.pluginId);
    if (!source) throw Error("session plugin missing from projection");
    const tags = [...(source.tags ?? [])].sort(compare), dependencies = member.dependencies.map(edge => edge.pluginId).sort(compare);
    if (new Set(tags).size !== tags.length || new Set(dependencies).size !== dependencies.length) throw Error("duplicate plugin metadata");
    return { pluginId: member.pluginId, tags, dependencies };
  }).sort((a, b) => compare(a.pluginId, b.pluginId));
  const payload = { variant: input.session.variant, profile: input.profile, plugins };
  const roster: ScopedPluginRosterV1 = { schema: "semio.playground.scoped-plugin-roster/v1", ...payload, revision: createHash("sha256").update(JSON.stringify(payload)).digest("hex") };
  if (new TextEncoder().encode(JSON.stringify(roster)).byteLength > schema.definitions.Protocol.const.maximumEncodedBytes) throw Error("scoped plugin roster exceeds transport bound");
  return parseScopedPluginRosterV1(roster);
}

