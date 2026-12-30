/** 🎯️ The mounted editor owns its surface and any explicit pane address. */
export function surfaceActionArgs(surfaceId: string, args?: Record<string, unknown>, windowId?: string): Record<string, unknown> {
  return windowId === undefined ? { ...args, surfaceId } : { ...args, surfaceId, windowId };
}
