/** 🌅️ Resolves the first arm of an addressed window from its authored utility declaration. */
export type InitialWindowUtilityInput = Readonly<{
  windowId: string;
  utilityIds: readonly string[];
  initialUtilityId: string | null;
  activeUtilityByWindowId: Readonly<Record<string, string | null>>;
}>;

/** 🪛️ A one-time authority write; an existing nullable register remains authoritative. */
export type InitialWindowUtilityResolution = Readonly<{ write: boolean; utilityId: string | null }>;

/** 🧭️ Preserves resolved arms and clears, independently of app-wide tools. */
export function resolveInitialWindowUtility(input: InitialWindowUtilityInput): InitialWindowUtilityResolution {
  if (input.initialUtilityId !== null && !input.utilityIds.includes(input.initialUtilityId)) throw new Error("initial utility must be accepted by its window kind");
  if (Object.hasOwn(input.activeUtilityByWindowId, input.windowId)) return { write: false, utilityId: input.activeUtilityByWindowId[input.windowId]! };
  return { write: true, utilityId: input.initialUtilityId };
}

/** 🪟️ Plans first admission for each declared window instance. */
export function initialWindowUtilityWrites(windows: readonly Readonly<{ id: string; windowKindId: string }>[], kinds: readonly Readonly<{ id: string; utilities: readonly string[]; initialUtilityId?: string }>[], activeUtilityByWindowId: Readonly<Record<string, string | null>>): ReadonlyArray<Readonly<{ windowId: string; utilityId: string | null }>> {
  if (!windows.length) return [];
  const byKind = new Map(kinds.map(kind => [kind.id, kind]));
  return windows.flatMap(window => {
    const kind = byKind.get(window.windowKindId);
    if (!kind) return [];
    const result = resolveInitialWindowUtility({ windowId: window.id, utilityIds: kind.utilities, initialUtilityId: kind.initialUtilityId ?? null, activeUtilityByWindowId });
    return result.write ? [{ windowId: window.id, utilityId: result.utilityId }] : [];
  });
}
