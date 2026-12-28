import type { LocalizedLabel } from "@semio-tech/framework-manifest/generated/ui-axes";
import { parseLocalizedLabelV1 } from "@semio-tech/framework-manifest/localized-labels";

export type WgpuDynamicExtensionRecord = {
  readonly extensionId: string;
  readonly directoryName: string;
  readonly version: string;
  readonly label: LocalizedLabel;
  readonly extends: string;
  readonly moduleUrl: string;
  readonly packageHash: string;
  readonly installedAt: number;
};

export type WgpuPreparedDynamicExtensionV1 = {
  readonly handle: unknown;
  readonly manifest: { readonly pluginId: string; readonly version: string };
  publish(): void;
  dispose(): Promise<void>;
};

export type WgpuExtensionStoreRoster = {
  readonly storeId: string;
  readonly revision: number;
  readonly extensions: readonly WgpuDynamicExtensionRecord[];
};

/** 🧾️ Reads the durable Store identity and revision together with the roster they name. */
export function parseWgpuExtensionStoreRoster(value: unknown): WgpuExtensionStoreRoster {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("extension-store.invalid-roster");
  if (Object.keys(value).sort().join(",") !== "extensions,revision,storeId") throw new Error("extension-store.invalid-roster");
  const { storeId, revision, extensions } = value as Record<string, unknown>;
  if (typeof storeId !== "string" || !/^[a-f0-9]{32}$/u.test(storeId) || typeof revision !== "number" || !Number.isSafeInteger(revision) || revision < 0 || !Array.isArray(extensions) || extensions.length > 256) throw new Error("extension-store.invalid-roster");
  const records = extensions.map(parseWgpuDynamicExtensionRecord);
  if (new Set(records.map(record => record.extensionId)).size !== records.length) throw new Error("extension-store.duplicate-owner");
  return { storeId, revision, extensions: records };
}

type PrepareWgpuDynamicExtension = (record: WgpuDynamicExtensionRecord, signal: AbortSignal) => Promise<WgpuPreparedDynamicExtensionV1>;

export const WGPU_DYNAMIC_EXTENSION_INSTALL_GLOBAL = "semioWgpuInstallExtension";
export const WGPU_DYNAMIC_EXTENSION_RETIRE_GLOBAL = "semioWgpuRetireExtension";

/** 🚪️ The two page/Worker globals the Rust shell's `js_plugin_install_door` calls; declared once so `globalThis` is a door host. */
export type WgpuDynamicExtensionDoorHost = {
  [WGPU_DYNAMIC_EXTENSION_INSTALL_GLOBAL]?: (recordJson: string) => Promise<WgpuDynamicExtensionLeaseV1>;
  [WGPU_DYNAMIC_EXTENSION_RETIRE_GLOBAL]?: (extensionId: string) => Promise<void>;
};

declare global {
  var semioWgpuInstallExtension: WgpuDynamicExtensionDoorHost[typeof WGPU_DYNAMIC_EXTENSION_INSTALL_GLOBAL];
  var semioWgpuRetireExtension: WgpuDynamicExtensionDoorHost[typeof WGPU_DYNAMIC_EXTENSION_RETIRE_GLOBAL];
}

export function parseWgpuDynamicExtensionRecord(input: unknown): WgpuDynamicExtensionRecord {
  if (!input || typeof input !== "object" || Array.isArray(input)) throw new Error("extension-install.record: expected object");
  const row = input as Record<string, unknown>;
  const fields = ["extensionId", "directoryName", "version", "extends", "moduleUrl", "packageHash"] as const;
  if (Object.keys(row).sort().join(",") !== [...fields, "label", "installedAt"].sort().join(",")) throw new Error("extension-install.record: fields mismatch");
  for (const field of fields) if (typeof row[field] !== "string" || row[field].length === 0) throw new Error(`extension-install.record: invalid ${field}`);
  if (!Number.isSafeInteger(row.installedAt) || Number(row.installedAt) < 0) throw new Error("extension-install.record: invalid installedAt");
  const record = row as Omit<WgpuDynamicExtensionRecord, "label">;
  return Object.freeze({
    extensionId: record.extensionId,
    directoryName: record.directoryName,
    version: record.version,
    label: parseLocalizedLabelV1(row.label, "extension-install.record label"),
    extends: record.extends,
    moduleUrl: record.moduleUrl,
    packageHash: record.packageHash,
    installedAt: record.installedAt,
  });
}

function parseWgpuDynamicExtensionJson(recordJson: string): WgpuDynamicExtensionRecord {
  let decoded: unknown;
  try { decoded = JSON.parse(recordJson); }
  catch { throw new Error("extension-install.record: invalid JSON"); }
  return parseWgpuDynamicExtensionRecord(decoded);
}

export type WgpuDynamicExtensionLeaseV1 = {
  readonly handle: unknown;
  commit(): void;
  cancel(): Promise<void>;
};

/** 🪪️ Admits identity and version before handing a staged bridge to the shell. */
async function prepareWgpuDynamicExtension(record: WgpuDynamicExtensionRecord, prepare: PrepareWgpuDynamicExtension, signal: AbortSignal) {
  signal.throwIfAborted();
  const candidate = await prepare(record, signal);
  try {
    signal.throwIfAborted();
    if (candidate.manifest.pluginId !== record.extensionId) throw new Error(`extension-install.identity: expected ${record.extensionId}, received ${candidate.manifest.pluginId}`);
    if (candidate.manifest.version !== record.version) throw new Error(`extension-install.version: expected ${record.version}, received ${candidate.manifest.version}`);
  } catch (error) {
    try { await candidate.dispose(); }
    catch (cleanup) { throw new AggregateError([error, cleanup], "extension-install.cleanup-failed"); }
    throw error;
  }
  const settlement = Promise.withResolvers<void>();
  let owned = true;
  let disposal: Promise<void> | undefined;
  const finish = () => {
    signal.removeEventListener("abort", withdraw);
    settlement.resolve();
  };
  const cancel = (): Promise<void> => {
    if (!owned) return disposal ?? Promise.resolve();
    owned = false;
    disposal = Promise.resolve().then(() => candidate.dispose());
    void disposal.then(finish, finish);
    return disposal;
  };
  const withdraw = () => { void cancel().catch(error => console.error("WGPU extension candidate disposal failed", error)); };
  const lease: WgpuDynamicExtensionLeaseV1 = {
    handle: candidate.handle,
    commit() {
      if (!owned) throw new Error("extension-install.settled");
      signal.throwIfAborted();
      try { candidate.publish(); }
      catch (error) { withdraw(); throw error; }
      owned = false;
      finish();
    },
    cancel,
  };
  signal.addEventListener("abort", withdraw, { once: true });
  return { lease, settled: settlement.promise };
}

export async function admitWgpuDynamicExtension(recordJson: string, prepare: PrepareWgpuDynamicExtension, signal = new AbortController().signal): Promise<WgpuDynamicExtensionLeaseV1> {
  const { lease } = await prepareWgpuDynamicExtension(parseWgpuDynamicExtensionJson(recordJson), prepare, signal);
  return lease;
}

/** 🚪️ Serializes mutation of one extension through shell admission and candidate disposal. */
export function installWgpuDynamicExtensionDoor(
  host: WgpuDynamicExtensionDoorHost,
  prepare: PrepareWgpuDynamicExtension,
  retire: (extensionId: string) => Promise<void>,
): void {
  const installs = new Map<string, AbortController>();
  const tails = new Map<string, Promise<void>>();
  const run = <T>(id: string, mutate: () => Promise<T>): Promise<T> => {
    const result = (tails.get(id) ?? Promise.resolve()).then(mutate);
    const tail = result.then(() => {}, () => {});
    tails.set(id, tail);
    void tail.then(() => { if (tails.get(id) === tail) tails.delete(id); });
    return result;
  };
  host[WGPU_DYNAMIC_EXTENSION_INSTALL_GLOBAL] = async recordJson => {
    const record = parseWgpuDynamicExtensionJson(recordJson);
    const id = record.extensionId;
    installs.get(id)?.abort();
    const abort = new AbortController();
    installs.set(id, abort);
    const ready = Promise.withResolvers<WgpuDynamicExtensionLeaseV1>();
    void run(id, async () => {
      const { lease, settled } = await prepareWgpuDynamicExtension(record, prepare, abort.signal);
      ready.resolve(lease);
      await settled;
    }).catch(ready.reject).finally(() => { if (installs.get(id) === abort) installs.delete(id); });
    return ready.promise;
  };
  host[WGPU_DYNAMIC_EXTENSION_RETIRE_GLOBAL] = async extensionId => {
    if (!extensionId) throw new Error("extension-retire.identity: missing extensionId");
    installs.get(extensionId)?.abort();
    return run(extensionId, () => retire(extensionId));
  };
}
