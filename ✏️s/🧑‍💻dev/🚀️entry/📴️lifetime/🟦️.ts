/** 📴 Disposes an editor on document exit and keeps it alive during a browser history restore. */
export function onDocumentExit(target: EventTarget, dispose: () => void): () => void {
  const remove = () => target.removeEventListener("pagehide", hide);
  const hide = (event: Event) => {
    if ((event as PageTransitionEvent).persisted) return;
    remove();
    dispose();
  };
  target.addEventListener("pagehide", hide);
  return remove;
}

/** ⏳️ Stops unfinished editor work on document exit and disposes any late mount. */
export async function mountWhileDocumentActive(
  target: EventTarget,
  mount: (signal: AbortSignal) => Promise<{ dispose: () => void }>,
): Promise<{ dispose: () => void }> {
  const operation = new AbortController();
  const dispose = () => operation.abort();
  const detach = onDocumentExit(target, dispose);
  operation.signal.addEventListener("abort", detach, { once: true });
  try {
    const mounted = await mount(operation.signal);
    if (operation.signal.aborted) mounted.dispose();
    else operation.signal.addEventListener("abort", () => mounted.dispose(), { once: true });
    return { dispose };
  } catch (error) {
    dispose();
    throw error;
  }
}
