/** 🪟️ Binds action arguments to their mounted surface and, when owned by the emitter, its window. */
export function surfaceActionArgs(surfaceId: string, args?: Readonly<Record<string, unknown>>, windowId?: string): Record<string, unknown> {
  return windowId === undefined ? { ...args, surfaceId } : { ...args, surfaceId, windowId };
}
