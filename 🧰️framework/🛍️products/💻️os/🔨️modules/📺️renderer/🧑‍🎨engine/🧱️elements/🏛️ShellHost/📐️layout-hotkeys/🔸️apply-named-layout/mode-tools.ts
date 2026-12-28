/** 🛠️ Keeps an active tool only while the destination mode declares it. */
export function activeToolForModeV1(modes: readonly { readonly id: string; readonly tools?: readonly string[] }[], modeId: string, activeToolId: string | null): string | null {
  return activeToolId !== null && modes.find(mode => mode.id === modeId)?.tools?.includes(activeToolId) ? activeToolId : null;
}
