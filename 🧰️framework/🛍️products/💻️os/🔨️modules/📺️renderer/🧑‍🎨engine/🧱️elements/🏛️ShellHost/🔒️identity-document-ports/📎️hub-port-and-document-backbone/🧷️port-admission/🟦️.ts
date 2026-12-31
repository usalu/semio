/** 🧷️ Admits a prepared port only while its exact owner is current. */
export async function admitPreparedDocumentPortV1<Port>(
  current: () => boolean, bind: (prepared: (port: Port) => void) => Promise<unknown>,
  install: (port: Port) => void, retire: (port: Port, failed: boolean) => Promise<void>, commit: () => void,
): Promise<Port | undefined> {
  let candidate: Port | undefined;
  try {
    await bind(port => { candidate = port; if (current()) install(port); });
  } catch (error) {
    if (candidate !== undefined) await retire(candidate, true);
    throw error;
  }
  if (!current()) {
    if (candidate !== undefined) await retire(candidate, false);
    return;
  }
  commit();
  return candidate;
}

/** 🪪️ Finalizes only a current candidate and releases its exact port once. */
export function createDocumentPortLeaseV1(current: () => boolean, finalize: () => void, release: () => Promise<void>): Readonly<{ commit(): boolean; retire(): Promise<void> }> {
  let retirement: Promise<void> | undefined, committed = false;
  return {
    commit: () => {
      if (retirement !== undefined || !current()) return false;
      if (!committed) { committed = true; finalize(); }
      return true;
    },
    retire: () => retirement ??= release(),
  };
}
