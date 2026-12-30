/** 🚰️ Plugin sources: the development, bundled and extension sources, their events, module acquisition and multiplexing.
 *
 * 🧱️ Child module of `🎠️kernel`; importers import this module directly, and the kernel package entry {@link ../📦️packages/🟦️typescript/🟦️.ts} lists its public names.
 */

import { pluginDescriptorUrl } from "../🛂️descriptor-admission/🟦️.ts";
import { dependsOnToPluginDependencies, type PluginRegistryEntry } from "../🗂️plugin-registry/🟦️.ts";
import { type PluginCatalog } from "../📚️plugin-catalog/🟦️.ts";
import extensionSnapshotSchema from "./🧬️schema/📦️extension-snapshot.json" with { type: "json" };

// #region 🎠️Kernel
//#region 🔌️PluginSource
/** 🔌️ One entry of an availability stream: either the full set of currently-built plugins sent
 * once on connect (a reconnecting/late-connecting browser must not miss builds that already finished),
 * or a single plugin's rebuild landing. `rebuiltAt` is the artifact's build timestamp and doubles as
 * the cache-busting query value {@link PluginSource.moduleUrl} mints. */
export type PluginSourceEvent =
  | { readonly kind: "snapshot"; readonly plugins: readonly PluginAvailability[] }
  | ({ readonly kind: "built"; readonly rebuiltAt: number } & PluginAvailability)
  | { readonly kind: "removed"; readonly pluginId: string };

/** 🆕️ One plugin that can be loaded now. `moduleUrl` is set for a module installed while the host runs, which no build
 * catalog lists. */
export type PluginAvailability = { readonly pluginId: string; readonly rebuiltAt?: number; readonly moduleUrl?: string };

/** 📈️ Bytes one module acquisition has verified so far, out of every byte it must verify. */
export type PluginModuleAcquisitionProgress = {
  readonly completedBytes: number;
  readonly totalBytes: number;
  /** 🔁️ Present while one file is fetched again after a transient answer: this attempt and the policy's maximum. */
  readonly retry?: { readonly attempt: number; readonly of: number };
};

/** 🛑️ How a caller bounds one module acquisition: its cancellation and its progress listener. */
export type PluginModuleAcquisition = { readonly signal: AbortSignal; readonly onProgress?: (progress: PluginModuleAcquisitionProgress) => void; readonly expectedModuleUrl?: string };

/** 📦️ One acquired module: the URL to load and the build stamp the loaded module is at least as new as.
 * The stamp is what later availability events are compared against, so the connect-time `snapshot` of
 * the very build a boot install just loaded is recognised as a replay instead of a newer build. */
export type PluginModuleAcquired = {
  readonly moduleUrl: string;
  readonly rebuiltAt: number | undefined;
  /** 🕰️ The observed build behind a mutable development URL. Null means no build has been observed. */
  readonly sourceRebuiltAt?: number | null;
};

/** 🚫️ A source that cannot serve `pluginId`'s module on this device — not listed, or its module is not
 * served here. A multiplexed source asks the next one; every other failure stays a failure. */
export class PluginModuleUnavailableError extends Error {
  override readonly name = "PluginModuleUnavailableError";
  readonly sourceId: string;
  readonly pluginId: string;
  constructor(sourceId: string, pluginId: string, detail: string) {
    super(`plugin module ${pluginId} is unavailable from source ${sourceId}: ${detail}`);
    this.sourceId = sourceId;
    this.pluginId = pluginId;
  }
}

/** 🔎️ Answers whether a locally served module is actually served here: its descriptor must answer. A
 * device that never staged a plugin answers 404 for it, and that is an unavailability, not a fault.
 * Chromium exposes an empty response stream for HEAD. Reading it lets the probe finish before the
 * body-bearing descriptor request starts. */
async function requireServedPluginModule(sourceId: string, pluginId: string, moduleUrl: string, signal: AbortSignal): Promise<void> {
  const response = await fetch(pluginDescriptorUrl(moduleUrl), { method: "HEAD", signal, cache: "no-store" });
  await response.arrayBuffer();
  if (!response.ok) throw new PluginModuleUnavailableError(sourceId, pluginId, `descriptor answered HTTP ${response.status}`);
}

/**
 * 🔃️ Where the shell's incremental plugin runtime (install/uninstall/reload — see the react
 * renderer's plugin panel) gets its catalog, its modules and its availability notifications from. The
 * dev, bundled and extension sources serve modules staged beside the shell; the hub source
 * (`🔌️plugin/📇️registry/🌎️hub-source`) installs trusted catalog modules on first use. The shell only
 * ever depends on this interface.
 */
export interface PluginSource {
  readonly id: string;
  /** 🪛️ Every plugin this source can currently install (built or not — the panel shows "available"
   * entries that haven't finished their first build yet). The signal withdraws asynchronous reads. */
  list(signal?: AbortSignal): Promise<readonly PluginRegistryEntry[]>;
  /** 🧰️ Makes one install/reload of `pluginId` importable and answers its concrete module URL and stamp: a
   * local source checks the module is served and cache-busts it with `rebuiltAt` (its own boot version
   * before any `built` event, which then is the stamp); a remote source downloads and verifies it first,
   * reporting progress and honouring cancellation, and stamps it with the moment it was acquired.
   * {@link PluginModuleUnavailableError} means "not from here". */
  acquireModule(pluginId: string, rebuiltAt: number | undefined, acquisition: PluginModuleAcquisition): Promise<PluginModuleAcquired>;
  /** 👂️ Subscribes to availability events; returns an unsubscribe function. Fires an immediate `snapshot`
   * on subscribe against sources that support it (the dev source's watch stream sends one on every fresh
   * open, including after a reconnect that could not resume). */
  subscribe(listener: (event: PluginSourceEvent) => void): () => void;
}

/** 📡️ One availability stream the source's owner opened for it: every raw event goes to `listener`; answers the
 * unsubscribe. The owner decides the transport (the `s` shell: one route of its page's stream channel, so no watch holds an
 * HTTP/1.1 connection of its origin); the kernel only reads events. */
export type PluginSourceWatch = (listener: (event: unknown) => void) => () => void;

const pluginSourceEventOf = (event: unknown): PluginSourceEvent | undefined => {
  if (typeof event !== "object" || event === null) return undefined;
  const row = event as { readonly kind?: unknown; readonly plugins?: unknown; readonly pluginId?: unknown; readonly rebuiltAt?: unknown };
  if (row.kind === "snapshot" && Array.isArray(row.plugins)) return event as PluginSourceEvent;
  if (row.kind === "built" && typeof row.pluginId === "string" && typeof row.rebuiltAt === "number") return event as PluginSourceEvent;
  return undefined;
};

/** 🆕️ `PluginSource` backed by an injected dev catalog and the availability stream its owner opens for it
 * ({@link PluginSourceWatch}); every subscription is its own stream, and an event that is not an availability event is
 * refused with one warning. */
export function createDevPluginSource(registry: readonly PluginRegistryEntry[], watch: PluginSourceWatch): PluginSource {
  const byId = new Map(registry.map((entry) => [entry.pluginId, entry] as const));
  const bootVersion = Date.now();
  const builds = new Map<string, number>();
  const rememberBuild = (availability: PluginAvailability) => {
    if (typeof availability?.pluginId !== "string") return;
    const { pluginId, rebuiltAt } = availability;
    if (rebuiltAt === undefined || !Number.isSafeInteger(rebuiltAt) || rebuiltAt < 0 || !byId.has(pluginId)) return;
    if (rebuiltAt > (builds.get(pluginId) ?? -1)) builds.set(pluginId, rebuiltAt);
  };
  return {
    id: "dev",
    async list() {
      return registry;
    },
    async acquireModule(pluginId, rebuiltAt, acquisition) {
      const entry = byId.get(pluginId);
      if (!entry) throw new PluginModuleUnavailableError("dev", pluginId, "no registry entry");
      if (acquisition.expectedModuleUrl !== undefined && acquisition.expectedModuleUrl !== entry.moduleUrl) throw new PluginModuleUnavailableError("dev", pluginId, "different announced generation");
      await requireServedPluginModule("dev", pluginId, entry.moduleUrl, acquisition.signal);
      const separator = entry.moduleUrl.includes("?") ? "&" : "?";
      const latest = builds.get(pluginId);
      const stamp = rebuiltAt === undefined ? latest ?? bootVersion : Math.max(rebuiltAt, latest ?? rebuiltAt);
      return { moduleUrl: `${entry.moduleUrl}${separator}v=${stamp}`, rebuiltAt: stamp, sourceRebuiltAt: latest ?? null };
    },
    subscribe(listener) {
      return watch((event) => {
        const availability = pluginSourceEventOf(event);
        if (availability === undefined) {
          console.warn("plugin source \"dev\" refused a watch event that is not an availability event", event);
          return;
        }
        if (availability.kind === "snapshot") for (const row of availability.plugins) rememberBuild(row);
        if (availability.kind === "built") rememberBuild(availability);
        listener(availability);
      });
    },
  };
}

declare const __SEMIO_BUNDLED_PLUGIN_CACHE_VERSION__: string | null;

/** 🧊️ Shared release stamp for preloaded cores and bundled modules in a stamped build. */
export function bundledPluginCacheVersionV1(): string | undefined {
  return typeof __SEMIO_BUNDLED_PLUGIN_CACHE_VERSION__ === "string" && __SEMIO_BUNDLED_PLUGIN_CACHE_VERSION__ || undefined;
}

/** 🎁️ `PluginSource` for shipped static hosts: every registry entry is already materialized
 * beside the HTML bundle, so there is no dev-server SSE `/watch` endpoint to announce availability.
 * `subscribe` replays one immediate `snapshot` (same shape the dev endpoint sends on connect) so the
 * shell's install pump loads the full expanded registry — plugins and bundled flow extensions — without
 * waiting on `EventSource`. `announced` narrows the snapshot to the entries this host installs at once; every entry of
 * `registry` stays acquirable. Each row names its module, so an entry outside the boot plan installs too. */
export function createBundledPluginSource(registry: readonly PluginRegistryEntry[], announced: readonly PluginRegistryEntry[] = registry): PluginSource {
  const byId = new Map(registry.map((entry) => [entry.pluginId, entry] as const));
  const bootVersion = Date.now();
  const cacheVersion = bundledPluginCacheVersionV1();
  const snapshot: PluginSourceEvent = { kind: "snapshot", plugins: announced.map((entry) => ({ pluginId: entry.pluginId, rebuiltAt: undefined, moduleUrl: entry.moduleUrl })) };
  return {
    id: "bundled",
    async list() {
      return registry;
    },
    async acquireModule(pluginId, rebuiltAt, acquisition) {
      const entry = byId.get(pluginId);
      if (!entry) throw new PluginModuleUnavailableError("bundled", pluginId, "no registry entry");
      if (acquisition.expectedModuleUrl !== undefined && acquisition.expectedModuleUrl !== entry.moduleUrl) throw new PluginModuleUnavailableError("bundled", pluginId, "different announced generation");
      await requireServedPluginModule("bundled", pluginId, entry.moduleUrl, acquisition.signal);
      const separator = entry.moduleUrl.includes("?") ? "&" : "?";
      const stamp = rebuiltAt ?? bootVersion;
      return { moduleUrl: `${entry.moduleUrl}${separator}v=${encodeURIComponent(rebuiltAt ?? cacheVersion ?? bootVersion)}`, rebuiltAt: stamp };
    },
    subscribe(listener) {
      queueMicrotask(() => listener(snapshot));
      return () => {};
    },
  };
}

type ExtensionSourceWireEvent =
  | { readonly kind: "snapshot"; readonly extensions: readonly { readonly extensionId: string; readonly installedAt: number; readonly moduleUrl: string }[] }
  | { readonly kind: "installed"; readonly extensionId: string; readonly installedAt: number; readonly moduleUrl: string }
  | { readonly kind: "uninstalled"; readonly extensionId: string };

/** 🏪️ Converts the extension store's install vocabulary into the runtime's plugin availability vocabulary. */
export function extensionSourceEventToPluginSourceEvent(event: ExtensionSourceWireEvent): PluginSourceEvent {
  if (event.kind === "snapshot") {
    if (!Array.isArray(event.extensions)) throw new Error("snapshot extensions must be an array");
    return { kind: "snapshot", plugins: event.extensions.map((extension) => ({ pluginId: extension.extensionId, rebuiltAt: extension.installedAt, moduleUrl: extension.moduleUrl })) };
  }
  if (event.kind === "installed") return { kind: "built", pluginId: event.extensionId, rebuiltAt: event.installedAt, moduleUrl: event.moduleUrl };
  if (event.kind === "uninstalled") return { kind: "removed", pluginId: event.extensionId };
  throw new Error("unknown extension source event kind");
}

/** 🧩️ Registry rows for flow extensions — shared by {@link createExtensionSource} and static
 * {@link createBundledPluginSource} hosts. */
export function extensionRegistryFromCatalog(catalog: PluginCatalog): readonly PluginRegistryEntry[] {
  return catalog.extensions.map((target) => ({
    pluginId: target.pluginId,
    moduleUrl: catalog.extensionModuleUrl(target.pluginId),
    contributes: target.contributes,
    consumes: target.consumes,
    activationEvents: target.activationEvents,
    ...(target.tags === undefined ? {} : { tags: target.tags }),
    dependencies: dependsOnToPluginDependencies(target.dependsOn),
  }));
}

/** 📚️ `PluginSource` backed by an extension catalog and the install stream its owner opens for it
 * ({@link PluginSourceWatch}). Catalog rows come from the injected {@link PluginCatalog}'s `extensions`; an extension the
 * stream announces adds its own module, listed and acquired like a catalog row until the stream removes it. `subscribe`
 * normalizes the extension wire vocabulary per listener. */
export function createExtensionSource(catalog: PluginCatalog, watch: PluginSourceWatch): PluginSource {
  const registry = extensionRegistryFromCatalog(catalog);
  const byId = new Map(registry.map((entry) => [entry.pluginId, entry] as const));
  type Row = { readonly extensionId: string; readonly installedAt: number; readonly moduleUrl: string; readonly tags: readonly string[]; readonly dependencies: readonly { readonly pluginId: string; readonly version: string }[] };
  type Snapshot = { readonly kind: "snapshot"; readonly epoch: string; readonly revision: number; readonly extensions: readonly Row[] };
  const installed = new Map<string, Row>();
  let latestEpoch = "", latestRevision = -1;
  let latestFingerprint = "";
  const retiredEpochs = new Set<string>();
  const decode = (value: unknown): Snapshot => {
    if (!value || typeof value !== "object" || Array.isArray(value)) throw Error("extension snapshot must be an object");
    const row = value as Record<string, unknown>;
    if (Object.keys(row).sort().join(",") !== "epoch,extensions,kind,revision" || row.kind !== "snapshot" || typeof row.epoch !== "string" || !new RegExp(extensionSnapshotSchema.properties.epoch.pattern, "u").test(row.epoch) || !Number.isSafeInteger(row.revision) || Number(row.revision) < extensionSnapshotSchema.properties.revision.minimum || !Array.isArray(row.extensions) || row.extensions.length > extensionSnapshotSchema.properties.extensions.maxItems) throw Error("invalid extension snapshot");
    const ids = new Set<string>();
    const policy = extensionSnapshotSchema.properties.extensions.items.properties;
    const extensions: Row[] = [];
    for (const item of row.extensions) {
      if (!item || typeof item !== "object" || typeof item.extensionId !== "string" || !item.extensionId || ids.has(item.extensionId) || typeof item.moduleUrl !== "string" || !item.moduleUrl || !Number.isSafeInteger(item.installedAt) || item.installedAt < 0) throw Error("invalid extension snapshot member");
      if (!Array.isArray(item.tags) || item.tags.length > policy.tags.maxItems || new Set(item.tags).size !== item.tags.length || item.tags.some((tag: unknown) => typeof tag !== "string" || tag.length > policy.tags.items.maxLength || !new RegExp(policy.tags.items.pattern, "u").test(tag))) throw Error("invalid extension snapshot tags");
      if (!Array.isArray(item.dependencies) || item.dependencies.length > policy.dependencies.maxItems) throw Error("invalid extension snapshot dependencies");
      const dependencies = item.dependencies.map((dependency: unknown) => {
        if (!dependency || typeof dependency !== "object" || Array.isArray(dependency)) throw Error("invalid extension snapshot dependency");
        const value = dependency as Record<string, unknown>;
        if (Object.keys(value).sort().join(",") !== "pluginId,version" || typeof value.pluginId !== "string" || !value.pluginId || value.pluginId.length > policy.dependencies.items.properties.pluginId.maxLength || typeof value.version !== "string" || value.version.length > policy.dependencies.items.properties.version.maxLength || !new RegExp(policy.dependencies.items.properties.version.pattern, "u").test(value.version)) throw Error("invalid extension snapshot dependency");
        return { pluginId: value.pluginId, version: value.version };
      });
      if (new Set(dependencies.map((dependency: { pluginId: string }) => dependency.pluginId)).size !== dependencies.length) throw Error("duplicate extension snapshot dependency");
      ids.add(item.extensionId);
      extensions.push({ extensionId: item.extensionId, installedAt: item.installedAt, moduleUrl: item.moduleUrl, tags: [...item.tags], dependencies });
    }
    return { kind: "snapshot", epoch: row.epoch, revision: row.revision as number, extensions };
  };
  return {
    id: "extensions",
    async list(signal) {
      signal?.throwIfAborted();
      return [...registry.map(entry => { const row = installed.get(entry.pluginId); return row ? { ...entry, moduleUrl: row.moduleUrl, tags: row.tags, dependencies: row.dependencies } : entry; }), ...[...installed].filter(([pluginId]) => !byId.has(pluginId)).map(([pluginId, row]) => ({ pluginId, moduleUrl: row.moduleUrl, tags: row.tags, dependencies: row.dependencies }))];
    },
    async acquireModule(pluginId, rebuiltAt, acquisition) {
      const moduleUrl = installed.get(pluginId)?.moduleUrl ?? byId.get(pluginId)?.moduleUrl;
      if (moduleUrl === undefined) throw new PluginModuleUnavailableError("extensions", pluginId, "no registry entry");
      if (acquisition.expectedModuleUrl !== undefined && acquisition.expectedModuleUrl !== moduleUrl) throw new PluginModuleUnavailableError("extensions", pluginId, "announced generation has changed");
      return { moduleUrl: rebuiltAt === undefined ? moduleUrl : `${moduleUrl}${moduleUrl.includes("?") ? "&" : "?"}v=${rebuiltAt}`, rebuiltAt };
    },
    subscribe(listener) {
      let epoch = "", revision = -1;
      let previous = new Map<string, Row>();
      return watch((event) => {
        let snapshot: Snapshot;
        try {
          snapshot = decode(event);
        } catch (error) {
          console.warn("plugin source \"extensions\" refused an invalid snapshot", error);
          return;
        }
        if (retiredEpochs.has(snapshot.epoch)) return;
        if (latestEpoch !== snapshot.epoch) {
          if (latestEpoch) retiredEpochs.add(latestEpoch);
          if (retiredEpochs.size > 64) return;
          latestEpoch = snapshot.epoch;
          latestRevision = -1;
        }
        if (snapshot.revision < latestRevision || epoch === snapshot.epoch && snapshot.revision <= revision) return;
        const fingerprint = JSON.stringify(snapshot.extensions);
        if (snapshot.revision === latestRevision && fingerprint !== latestFingerprint) return;
        if (snapshot.revision > latestRevision) {
          latestRevision = snapshot.revision;
          latestFingerprint = fingerprint;
          installed.clear();
          for (const row of snapshot.extensions) installed.set(row.extensionId, row);
        }
        const next = new Map(snapshot.extensions.map(row => [row.extensionId, row] as const));
        if (!epoch) listener({ kind: "snapshot", plugins: snapshot.extensions.map(row => ({ pluginId: row.extensionId, rebuiltAt: row.installedAt, moduleUrl: row.moduleUrl })) });
        else {
          for (const [id] of previous) if (!next.has(id)) {
            const fallback = byId.get(id);
            if (fallback) listener({ kind: "built", pluginId: id, rebuiltAt: Date.now(), moduleUrl: fallback.moduleUrl });
            else listener({ kind: "removed", pluginId: id });
          }
          for (const [id, row] of next) {
            const old = previous.get(id);
            if (!old || old.moduleUrl !== row.moduleUrl || old.installedAt !== row.installedAt || JSON.stringify(old.tags) !== JSON.stringify(row.tags) || JSON.stringify(old.dependencies) !== JSON.stringify(row.dependencies)) listener({ kind: "built", pluginId: id, rebuiltAt: row.installedAt, moduleUrl: row.moduleUrl });
          }
        }
        epoch = snapshot.epoch;
        revision = snapshot.revision;
        previous = next;
      });
    },
  };
}

/** 🗂️ Merges multiple {@link PluginSource} implementations into one catalog the shell's
 * incremental runtime can treat as a single source. */
export function multiplexPluginSources(...sources: readonly PluginSource[]): PluginSource {
  if (sources.length === 0) throw new Error("multiplexPluginSources requires at least one source");
  if (sources.length === 1) { const source = sources[0]; if (!source) throw new Error("multiplexPluginSources requires an occupied source"); return source; }
  return {
    id: sources.map((source) => source.id).join("+"),
    async list(signal) {
      signal?.throwIfAborted();
      const lists = await Promise.all(sources.map(source => source.list(signal)));
      signal?.throwIfAborted();
      const merged = new Map<string, PluginRegistryEntry>();
      for (const entries of lists) {
        for (const entry of entries) {
          if (!merged.has(entry.pluginId)) merged.set(entry.pluginId, entry);
        }
      }
      return [...merged.values()];
    },
    async acquireModule(pluginId, rebuiltAt, acquisition) {
      const refusals: string[] = [];
      for (const source of sources) {
        try {
          const result = await source.acquireModule(pluginId, rebuiltAt, acquisition);
          if (acquisition.expectedModuleUrl !== undefined) {
            const expected = acquisition.expectedModuleUrl, suffix = result.moduleUrl.slice(expected.length);
            const stamped = result.moduleUrl.startsWith(expected) && (expected.includes("?") ? /^&v=[0-9]+$/u : /^\?v=[0-9]+$/u).test(suffix);
            if (result.moduleUrl !== expected && !stamped) throw new PluginModuleUnavailableError(source.id, pluginId, "different announced generation");
          }
          return result;
        } catch (error) {
          if (!(error instanceof PluginModuleUnavailableError)) throw error;
          refusals.push(error.message);
        }
      }
      throw new PluginModuleUnavailableError(sources.map((source) => source.id).join("+"), pluginId, refusals.join("; "));
    },
    subscribe(listener) {
      const unsubscribes = sources.map((source) => source.subscribe(listener));
      return () => {
        for (const unsubscribe of unsubscribes) unsubscribe();
      };
    },
  };
}
//#endregion 🔌️PluginSource
// #endregion 🎠️Kernel
