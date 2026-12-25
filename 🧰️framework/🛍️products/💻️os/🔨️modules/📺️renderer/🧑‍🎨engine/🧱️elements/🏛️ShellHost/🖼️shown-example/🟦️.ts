/** 🖼️ Which bundled example the picker names for a program's document, persisted local-only so that the name outlives a reload. */
import type { StoragePort } from "@semio-tech/framework";

const keyOf = (pluginId: string, appId: string): string => `semio.shell.shown-example.${pluginId}.${appId}`;

/** ✍️ Records the name the picker shows; the empty id says the document is no bundled example. */
export function writeShownExampleV1(storage: StoragePort, pluginId: string, appId: string, exampleId: string): void {
  storage.set(keyOf(pluginId, appId), exampleId);
}

/** 📖️ The recorded name, while the program still offers that example. */
export function readShownExampleV1(storage: StoragePort, pluginId: string, appId: string, offered: readonly { readonly id: string }[]): string {
  const kept = storage.get(keyOf(pluginId, appId));
  return offered.find((example) => example.id === kept)?.id ?? "";
}
