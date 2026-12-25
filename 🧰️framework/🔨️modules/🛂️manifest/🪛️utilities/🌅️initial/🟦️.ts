/** 🌅️ Resolves the first arm of an addressed window from its authored utility declaration. */
export type InitialWindowUtilityInput = Readonly<{
  windowId: string;
  utilityIds: readonly string[];
  initialUtilityId: string | null;
  activeUtilityByWindowId: Readonly<Record<string, string | null>>;
  activeToolId: string | null;
}>;

/** 🪛️ A one-time authority write; an existing nullable register remains authoritative. */
export type InitialWindowUtilityResolution = Readonly<{ write: boolean; utilityId: string | null }>;

/** 🧭️ Preserves resolved arms and clears, and respects a mode tool on first admission. */
export function resolveInitialWindowUtility(input: InitialWindowUtilityInput): InitialWindowUtilityResolution {
  if (input.initialUtilityId !== null && !input.utilityIds.includes(input.initialUtilityId)) throw new Error("initial utility must be accepted by its window kind");
  if (Object.hasOwn(input.activeUtilityByWindowId, input.windowId)) return { write: false, utilityId: input.activeUtilityByWindowId[input.windowId]! };
  return { write: true, utilityId: input.activeToolId === null ? input.initialUtilityId : null };
}

/** 🪟️ Plans first admission for each declared window instance. */
export function initialWindowUtilityWrites(windows: readonly Readonly<{ id: string; windowKindId: string }>[], kinds: readonly Readonly<{ id: string; utilities: readonly string[]; initialUtilityId?: string }>[], activeUtilityByWindowId: Readonly<Record<string, string | null>>, activeToolId: string | null): ReadonlyArray<Readonly<{ windowId: string; utilityId: string | null }>> {
  return windows.flatMap(window => {
    const kind = kinds.find(kind => kind.id === window.windowKindId);
    if (!kind) return [];
    const result = resolveInitialWindowUtility({ windowId: window.id, utilityIds: kind.utilities, initialUtilityId: kind.initialUtilityId ?? null, activeUtilityByWindowId, activeToolId });
    return result.write ? [{ windowId: window.id, utilityId: result.utilityId }] : [];
  });
}

/** 🤝️ What the last step saw: whose windows, in which mode, what each held, and the shared tool each mode had last. */
export type ModeUtilityMemory = Readonly<{ owner: string; modeId: string; held: Readonly<Record<string, string | null>>; remembered: Readonly<Record<string, string>> }>;

/** 🧾️ The app and window facts one {@link modeUtilityWrites} step reads. */
export type ModeUtilityInput = Readonly<{
  owner: string;
  modeId: string;
  modeIds: readonly string[];
  windows: readonly Readonly<{ id: string; windowKindId: string }>[];
  kinds: readonly Readonly<{ id: string; utilities: readonly string[] }>[];
  utilities: readonly Readonly<{ id: string; group?: string | null }>[];
  activeUtilityByWindowId: Readonly<Record<string, string | null>>;
}>;

/** 🤝️ A utility whose group names a mode of the app is that mode's shared tool: choosing or releasing it in one window does so in every window offering it, entering the mode arms the last one (else the first declared), leaving the mode releases it. */
export function modeUtilityWrites(input: ModeUtilityInput, memory: ModeUtilityMemory | null): Readonly<{ writes: ReadonlyArray<Readonly<{ windowId: string; utilityId: string | null }>>; memory: ModeUtilityMemory }> {
  const groups = new Map(input.utilities.map(utility => [utility.id, utility.group ?? null]));
  const modes = new Set(input.modeIds);
  const shared = (id: string | null) => id !== null && modes.has(groups.get(id) ?? "");
  const here = (id: string | null) => shared(id) && groups.get(id!) === input.modeId;
  const offered = (window: Readonly<{ windowKindId: string }>) => input.kinds.find(kind => kind.id === window.windowKindId)?.utilities.filter(id => shared(id) && here(id)) ?? [];
  const same = memory !== null && memory.owner === input.owner && memory.modeId === input.modeId;
  const known = (windowId: string) => same && Object.hasOwn(memory!.held, windowId);
  const remembered: Record<string, string> = { ...(memory?.owner === input.owner ? memory.remembered : {}) };
  const next: Record<string, string | null> = {};
  for (const window of input.windows) {
    const held = input.activeUtilityByWindowId[window.id] ?? null;
    next[window.id] = shared(held) && !here(held) ? null : held;
  }
  const chooser = input.windows.find(window => known(window.id) && next[window.id] !== memory!.held[window.id] && (here(next[window.id]!) || (next[window.id] === null && here(memory!.held[window.id]!))));
  if (chooser) {
    const chosen = next[chooser.id]!;
    const released = memory!.held[chooser.id]!;
    for (const window of input.windows) {
      if (chosen !== null && offered(window).includes(chosen)) next[window.id] = chosen;
      else if (chosen === null && next[window.id] === released) next[window.id] = null;
    }
  }
  const arriving = input.windows.filter(window => !known(window.id) && offered(window).length > 0);
  if (arriving.length > 0) {
    const tool = Object.values(next).find(here) ?? remembered[input.modeId] ?? input.utilities.find(utility => arriving.some(window => offered(window).includes(utility.id)))!.id;
    for (const window of arriving) if (offered(window).includes(tool)) next[window.id] = tool;
  }
  const armed = Object.values(next).find(here);
  if (armed) remembered[input.modeId] = armed;
  return {
    writes: input.windows.flatMap(window => next[window.id] === (input.activeUtilityByWindowId[window.id] ?? null) ? [] : [{ windowId: window.id, utilityId: next[window.id]! }]),
    memory: { owner: input.owner, modeId: input.modeId, held: next, remembered },
  };
}
