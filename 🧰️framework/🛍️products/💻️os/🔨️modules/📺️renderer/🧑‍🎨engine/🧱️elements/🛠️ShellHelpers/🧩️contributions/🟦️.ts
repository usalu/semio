// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHelpers/contributions/component.ts
/** 🧩️ The host→guest contributions push as an owned, per-instance unit — kept in its OWN module
 * (no React, no shell imports) so a law can drive it without pulling the shell's element graph, the way
 * `🏛️ShellHost/🩺️fault` is kept apart from `🏛️ShellHost` itself. Ticket 26/09/09/PROCEDURAL-3D-END-TO-END.
 */
// #endregion 🧲️Header

/** 🧩️ The session a contributions closure is installed INTO — the receiver, never the contributor. */
export type ContributionsSessionKey = {
  readonly pluginId: string;
  readonly appId: string;
  readonly instanceId: number;
  readonly consumedTopics: readonly string[];
};

/** 🪪️ The receiving instance: instance numbers are counted per plugin, so both name it. */
export type ContributionsReceiverKey = Pick<ContributionsSessionKey, "pluginId" | "instanceId">;

/** 🧩️ What ONE `publish` call actually did, so a caller logs a decision instead of inferring one. */
export type ContributionsPublishOutcome =
  | { readonly status: "installed"; readonly chars: number }
  | { readonly status: "unchanged" }
  | { readonly status: "empty" }
  | { readonly status: "retired" }
  | { readonly status: "failed"; readonly reason: string };

/** 🔌️ Everything the publisher needs from its host, as three ports over an `environment` the caller
 * captures per publish (the loaded plugin closure, the host/focused mode, the disabled extensions). */
export type ContributionsPublisherPorts<E> = {
  readonly registryGeneration: (environment: E) => string;
  readonly buildPack: (session: ContributionsSessionKey, environment: E) => string;
  readonly install: (session: ContributionsSessionKey, json: string, environment: E) => Promise<void>;
  readonly onInstalled?: (session: ContributionsSessionKey, json: string, environment: E) => void;
  readonly onRetired?: (receiver: { readonly pluginId: string; readonly appId: string; readonly instanceId: number }) => void;
};

/** 🎟️ The owner of a contributor mounted inside another app's surface. */
export type ContributionsReceiverLease = {
  readonly owner: object;
  readonly isCurrent: () => boolean;
};

export type ContributionsPublisher<E> = {
  readonly publish: (session: ContributionsSessionKey, environment: E, lease?: ContributionsReceiverLease) => Promise<ContributionsPublishOutcome>;
  readonly retire: (receiver: ContributionsReceiverKey) => void;
  readonly installedFor: (receiver: ContributionsReceiverKey) => string | null;
};

/** 🔢️ One serial per manifest object: a reloaded or updated program carries a new manifest, so its contributions are packed and pushed again. */
export function contributionRevisionV1(manifest: object): number {
  let serial = manifestSerials.get(manifest);
  if (serial === undefined) {
    serial = ++lastManifestSerial;
    manifestSerials.set(manifest, serial);
  }
  return serial;
}

const manifestSerials = new WeakMap<object, number>();
let lastManifestSerial = 0;

/**
 * 🧩️ The host→guest contributions push as its OWN owned, per-instance unit.
 *
 * 🏁️ It used to live inside `ShellHost.refreshUi`, behind that function's refresh-generation guard,
 * and to await a guest document read to cut the pack by operator reachability — so each push was
 * superseded inside its own read and the closure never crossed (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
 * The pack now depends on the receiver's `consumes` row and the loaded closure alone, so nothing is
 * awaited before the crossing.
 *
 * Each receiver app reuses its latest pack for the same topic scope and registry generation. It is installed per
 * `(pluginId, instanceId, content)`: the content is claimed BEFORE the guest crossing, so two overlapping
 * publishes never push it twice, and released when the crossing throws so a failure can be retried.
 * `retire(receiver)` forgets what an instance that went away had installed; a leased receiver is kept per owner of its lease.
 */
export function createContributionsPublisher<E>(ports: ContributionsPublisherPorts<E>): ContributionsPublisher<E> {
  const scopedPackLimit = 8;
  const packsByApp = new Map<string, { revision: string; json: string }>();
  type Delivery = { appId?: string; installed?: string; pending?: { json: string; done: Promise<"installed" | "unchanged" | "retired"> } };
  const deliveries = new Map<string, Delivery>();
  const receiverKey = ({ pluginId, instanceId }: ContributionsReceiverKey) => JSON.stringify([pluginId, instanceId]);
  const leasedDeliveries = new WeakMap<object, Delivery>();
  return {
    async publish(session, environment, lease) {
      try {
        if (lease && !lease.isCurrent()) return { status: "retired" };
        const appKey = JSON.stringify([session.pluginId, session.appId]);
        const topics = [...new Set(session.consumedTopics)].sort();
        const revision = JSON.stringify([ports.registryGeneration(environment), topics]);
        const cached = packsByApp.get(appKey);
        const json = cached?.revision === revision ? cached.json : ports.buildPack(session, environment);
        packsByApp.delete(appKey);
        packsByApp.set(appKey, { revision, json });
        if (packsByApp.size > scopedPackLimit) {
          const oldest = packsByApp.keys().next();
          if (!oldest.done) packsByApp.delete(oldest.value);
        }
        const id = receiverKey(session);
        const lookup = () => lease ? leasedDeliveries.get(lease.owner) : deliveries.get(id);
        const delivery: Delivery = lookup() ?? {};
        if (json.length === 0 || (json === "[]" && delivery.installed === undefined && delivery.pending === undefined)) return { status: "empty" };
        if (lease) leasedDeliveries.set(lease.owner, delivery);
        else deliveries.set(id, delivery);
        const isCurrent = () => lookup() === delivery && (!lease || lease.isCurrent());
        const pack = json;
        const previous = delivery.pending;
        if (previous?.json === pack) {
          const status = await previous.done;
          return { status: status === "retired" || !isCurrent() ? "retired" : "unchanged" };
        }
        if (!previous && delivery.installed === pack) return { status: "unchanged" };
        const install = async () => {
          if (!isCurrent()) return "retired" as const;
          if (delivery.installed === pack) return "unchanged" as const;
          await ports.install(session, pack, environment);
          if (!isCurrent()) return "retired" as const;
          delivery.installed = pack;
          delivery.appId = session.appId;
          ports.onInstalled?.(session, pack, environment);
          return "installed" as const;
        };
        const done = previous ? previous.done.then(install, install) : Promise.resolve().then(install);
        delivery.pending = { json: pack, done };
        try {
          const status = await done;
          return status === "installed" ? { status, chars: pack.length } : { status };
        } finally {
          if (delivery.pending?.done === done) delete delivery.pending;
        }
      } catch (error) {
        return { status: "failed", reason: error instanceof Error ? error.message : String(error) };
      }
    },
    retire(receiver) {
      const id = receiverKey(receiver);
      const delivery = deliveries.get(id);
      if (delivery?.installed !== undefined && delivery.appId !== undefined) ports.onRetired?.({ ...receiver, appId: delivery.appId });
      deliveries.delete(id);
    },
    installedFor: (receiver) => deliveries.get(receiverKey(receiver))?.installed ?? null,
  };
}
