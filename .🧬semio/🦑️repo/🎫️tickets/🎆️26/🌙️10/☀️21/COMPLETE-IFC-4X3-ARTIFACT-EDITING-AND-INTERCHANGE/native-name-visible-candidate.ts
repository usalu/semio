/** 🪪️ Ticket-only contract for joining a rendered selection to a fixed Name stage. */
export type NamePublication = Readonly<{
  plugin: string; app: string; instance: number; window: string; revision: string;
  selection: string; entityId: string; baseName: string; locale: "en" | "de";
}>;
export type NameFrontier = Readonly<{
  plugin: string; app: string; instance: number; window: string; revision: string;
  selection: string; locale: "en" | "de";
}>;
export type NameStage = Readonly<{
  action: "editSelectedName"; policy: "fixed"; window: string; revision: string;
  args: Readonly<{ entityId: string; baseName: string; name: string; expectedRevision: string; instanceId: number }>;
}>;

/** 🔒️ The caller must pass the resident authenticated selection publication, never action-supplied identity. */
export function selectedNameStage(publication: NamePublication, live: NameFrontier): NameStage | undefined {
  if (!publication.plugin || !publication.app || !publication.window || !publication.selection ||
      !Number.isSafeInteger(publication.instance) || publication.instance < 0 || publication.instance > 0xffffffff ||
      !/^[1-9][0-9]{0,19}$/.test(publication.entityId) || BigInt(publication.entityId) > 0xffffffffffffffffn ||
      !/^[0-9a-f]{64}$/.test(publication.revision) || new TextEncoder().encode(publication.baseName).length > 1020 ||
      publication.plugin !== live.plugin || publication.app !== live.app || publication.instance !== live.instance ||
      publication.window !== live.window || publication.revision !== live.revision ||
      publication.selection !== live.selection || publication.locale !== live.locale) return undefined;
  return { action: "editSelectedName", policy: "fixed", window: publication.window, revision: publication.revision,
    args: { entityId: publication.entityId, baseName: publication.baseName, name: publication.baseName,
      expectedRevision: publication.revision, instanceId: publication.instance } };
}
