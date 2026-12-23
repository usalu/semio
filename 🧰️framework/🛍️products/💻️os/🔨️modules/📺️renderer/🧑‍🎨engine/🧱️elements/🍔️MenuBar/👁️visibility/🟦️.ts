/** 👁️ Whether this device shows the menu bar: a local-only preference in the shell's own storage, shown until hidden. */
import { OsShellConfig, type StoragePort } from "@semio-tech/framework";

export const MENU_BAR_VISIBILITY_KEY = "os.shell.menu-bar";

const listeners = new Set<() => void>();

export function menuBarVisible(storage: StoragePort): boolean {
  return new OsShellConfig(storage).getPreference(MENU_BAR_VISIBILITY_KEY) !== "hidden";
}

export function toggleMenuBar(storage: StoragePort): void {
  new OsShellConfig(storage).setPreference(MENU_BAR_VISIBILITY_KEY, menuBarVisible(storage) ? "hidden" : "shown");
  for (const listener of listeners) listener();
}

export function subscribeMenuBarVisibility(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}
