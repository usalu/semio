/** 🧩️ Prepares exactly one declared plugin while the requesting Studio remains current. */
export async function prepareWorkflowPluginV1(pluginId: string, current: () => boolean, loaded: () => boolean, activate: (pluginId: string) => Promise<{ readonly active: readonly string[] }>, register: () => Promise<boolean> = async () => true): Promise<boolean> {
  if (!current()) return false;
  if (!loaded()) {
    const result = await activate(pluginId);
    if (!current() || !result.active.includes(pluginId) || !loaded()) return false;
  }
  return current() && await register() && current();
}
