// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHelpers/contributions/component.ts
/** 🧩️ The host→guest contributions push as an owned, per-instance unit — kept in its OWN module
 * (no React, no shell imports) so a law can drive it without pulling the shell's element graph, the way
 * `🏛️ShellHost/🩺️fault` is kept apart from `🏛️ShellHost` itself. Ticket 26/09/09/PROCEDURAL-3D-END-TO-END.
 */
// #endregion 🧲️Header

/** 🧩️ The session a contributions closure is installed INTO — the receiver, never the contributor. */
export type ContributionsSessionKey = { readonly pluginId: string; readonly instanceId: number };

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
};

export type ContributionsPublisher<E> = {
  readonly publish: (session: ContributionsSessionKey, environment: E) => Promise<ContributionsPublishOutcome>;
  readonly retire: (instanceId: number) => void;
  readonly installedFor: (instanceId: number) => string | null;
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
 * The pack is cut once per `(receiver plugin, registry generation)` and installed per
 * `(instanceId, content)`: the content is claimed BEFORE the guest crossing, so two overlapping
 * publishes never push it twice, and released when the crossing throws so a failure can be retried.
 * `retire(instanceId)` forgets what an instance that went away had installed.
 */
export function createContributionsPublisher<E>(ports: ContributionsPublisherPorts<E>): ContributionsPublisher<E> {
  const packByKey = new Map<string, string>();
  type Delivery = { installed?: string; pending?: { json: string; done: Promise<"installed" | "unchanged" | "retired"> } };
  const deliveries = new Map<number, Delivery>();
  return {
    async publish(session, environment) {
      try {
        const packKey = `${session.pluginId}::${ports.registryGeneration(environment)}`;
        let json = packByKey.get(packKey);
        if (json === undefined) {
          json = ports.buildPack(session, environment);
          packByKey.set(packKey, json);
        }
        if (json.length === 0 || (json === "[]" && deliveries.get(session.instanceId)?.installed === undefined && deliveries.get(session.instanceId)?.pending === undefined)) return { status: "empty" };
        const pack = json;
        const id = session.instanceId;
        const delivery: Delivery = deliveries.get(id) ?? {};
        deliveries.set(id, delivery);
        const previous = delivery.pending;
        if (previous?.json === pack) {
          const status = await previous.done;
          return { status: status === "retired" || deliveries.get(id) !== delivery ? "retired" : "unchanged" };
        }
        if (!previous && delivery.installed === pack) return { status: "unchanged" };
        const install = async () => {
          if (deliveries.get(id) !== delivery) return "retired" as const;
          if (delivery.installed === pack) return "unchanged" as const;
          await ports.install(session, pack, environment);
          if (deliveries.get(id) !== delivery) return "retired" as const;
          delivery.installed = pack;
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
    retire(instanceId) {
      deliveries.delete(instanceId);
    },
    installedFor: (instanceId) => deliveries.get(instanceId)?.installed ?? null,
  };
}
