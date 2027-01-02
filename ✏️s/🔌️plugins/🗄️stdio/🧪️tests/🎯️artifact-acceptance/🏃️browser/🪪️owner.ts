export const NATIVE_PROGRAM_TAB = '[data-slot="mode-dock-tab"][data-window-owner-program-id]';
export type ObservedProgramV1 = Readonly<{ id: string; pluginId: string; appId: string }>;

/** 🪪️ Reads the persistent mounted dock identities in a release browser. */
export function nativeProgramOwnersV1(tabs: readonly Element[]): ObservedProgramV1[] {
  const owners = new Map<string, ObservedProgramV1>();
  for (const tab of tabs) {
    const id = tab.getAttribute("data-window-owner-program-id");
    const pluginId = tab.getAttribute("data-window-owner-plugin-id");
    const appId = tab.getAttribute("data-window-owner-app-id");
    const windowId = tab.getAttribute("data-window-owner-window-id");
    if (!id || !pluginId || !appId || !windowId || tab.getAttribute("data-window-id") !== windowId) continue;
    const existing = owners.get(id);
    if (existing && (existing.pluginId !== pluginId || existing.appId !== appId)) throw Error("Conflicting mounted program " + id);
    owners.set(id, { id, pluginId, appId });
  }
  return [...owners.values()];
}
