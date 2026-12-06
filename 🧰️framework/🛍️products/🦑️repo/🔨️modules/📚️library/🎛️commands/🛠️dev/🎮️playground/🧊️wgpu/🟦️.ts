/** 🧊️ Ensures each WGPU browser publication matches its owning source projection. */
export async function ensureWgpuBrowserPublicationsV1(
  entries: readonly { readonly render: () => Promise<{ readonly path: string; readonly content: string }>; readonly generate: () => Promise<void> }[],
  read: (path: string) => string | undefined,
  prepare: () => Promise<void>,
): Promise<void> {
  await prepare();
  for (const entry of entries) {
    const artifact = await entry.render();
    if (read(artifact.path) !== artifact.content) await entry.generate();
  }
}

/** 🧾️ Requires a current source-bound renderer witness before serving. */
export async function ensureWgpuRendererPublicationV1(current: () => Promise<boolean>, build: () => Promise<void>, recover?: () => Promise<void>): Promise<void> {
  if (await current()) return;
  await build();
  if (await current()) return;
  if (recover) {
    await recover();
    if (await current()) return;
  }
  throw Error("current renderer Wasm witness required after build");
}

/** 🏪️ Holds the compiler store through its physical source and publication verification. */
export async function verifyWgpuCompilerStoreV1<T>(storage: { readonly recheck: () => Promise<void> }, verify: () => Promise<T>): Promise<T> {
  await storage.recheck();
  const result = await verify();
  await storage.recheck();
  return result;
}
