import type { ActivationManifestEntry, ActivationRegistry } from "@semio-tech/framework";

type RegistryV1 = Pick<ActivationRegistry, "manifestFor" | "replaceManifests">;
type PublicationStateV1 = { registry: RegistryV1; entry: ActivationManifestEntry; disposing: boolean; unregister?: () => void };
const states = new WeakMap<ManifestPublicationV1, PublicationStateV1>();

/** 📣️ One prepared handle's activation entry and identity-scoped release. */
export interface ManifestPublicationV1 {
  publish(): void;
  published(): boolean;
  beginDispose(): void;
  release(): void;
}

/** 🧷️ A snapshot of exact predecessors for one synchronous publication. */
export interface ManifestPublicationBatchV1 { publish(): void }

/** 🔁️ Claims exact predecessors for replacements and withdrawals. An explicit undefined predecessor requires registry absence. */
export function captureManifestPublicationBatchV1(publications: readonly ManifestPublicationV1[], predecessors?: readonly (ManifestPublicationV1 | undefined)[], withdrawals: readonly ManifestPublicationV1[] = []): ManifestPublicationBatchV1 {
  if (!publications.length && !withdrawals.length) throw new Error("plugin-publication.empty");
  const claimed = publications.map(publication => {
    const state = states.get(publication);
    if (!state || state.disposing || state.unregister) throw new Error("plugin-publication.not-staged");
    return state;
  });
  const registry = claimed[0]?.registry ?? states.get(withdrawals[0]!)?.registry;
  if (!registry) throw new Error("plugin-publication.invalid-predecessor");
  if (new Set(claimed).size !== claimed.length || claimed.some(state => state.registry !== registry) || new Set(claimed.map(state => state.entry.pluginId)).size !== claimed.length) throw new Error("plugin-publication.invalid-batch");
  if (predecessors && predecessors.length !== claimed.length) throw new Error("plugin-publication.invalid-predecessors");
  const owned = new Set<PublicationStateV1>();
  const requirePredecessor = (owner: ManifestPublicationV1, pluginId?: string): PublicationStateV1 => {
    const previous = states.get(owner);
    if (!previous || previous.registry !== registry || pluginId !== undefined && previous.entry.pluginId !== pluginId || previous.disposing || !previous.unregister) throw new Error("plugin-publication.invalid-predecessor");
    owned.add(previous);
    return previous;
  };
  const changes = claimed.map((state, index) => {
    const predecessor = predecessors?.[index];
    if (!predecessor) return { entry: state.entry, expected: predecessors === undefined ? registry.manifestFor(state.entry.pluginId) : undefined };
    return { entry: state.entry, expected: requirePredecessor(predecessor, state.entry.pluginId).entry };
  });
  const removals = withdrawals.map(owner => requirePredecessor(owner).entry);
  let published = false;
  return {
    publish() {
      if (published || claimed.some(state => state.disposing || state.unregister)) throw new Error("plugin-publication.not-staged");
      if ([...owned].some(state => state.disposing || !state.unregister)) throw new Error("plugin-publication.invalid-predecessor");
      const releases = registry.replaceManifests(changes, removals);
      for (let index = 0; index < claimed.length; index++) claimed[index]!.unregister = releases[index]!;
      published = true;
    },
  };
}

/** 📣️ Owns a prepared plugin's registry entry from publication until disposal finishes. */
export function createManifestPublication(registry: RegistryV1, entry: ActivationManifestEntry): ManifestPublicationV1 {
  const state: PublicationStateV1 = { registry, entry, disposing: false };
  const publication: ManifestPublicationV1 = {
    publish() {
      if (state.disposing) throw new Error("plugin-handle.closed");
      if (!state.unregister) captureManifestPublicationBatchV1([publication]).publish();
    },
    published() { return !state.disposing && state.unregister !== undefined && registry.manifestFor(entry.pluginId) === entry; },
    beginDispose() { state.disposing = true; },
    release() {
      state.disposing = true;
      const release = state.unregister;
      state.unregister = undefined;
      release?.();
    },
  };
  states.set(publication, state);
  return publication;
}
