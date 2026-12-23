/** 🗄️ The shell's artifact access over the person's artifacts on this device: the programs it has open and the documents
 * its local catalog keeps. Every operation goes through the owning program's own document, typed mutations, validation
 * and event log; a closed document is first opened in the background. An update is one transaction named by the
 * requester's mutation id, and a create names its document by it, so a repeated id changes nothing on any replica. Only a
 * few background-opened programs stay resident, the least recently used one leaving first.
 * @see ../../../../../🔌️plugin/🗿️artifact-access/🟦️.ts */
import { ArtifactAccessErrorV1, type ArtifactTargetV1, type ArtifactAccessPortV1, type ArtifactAnswerV1, type ArtifactReferenceV1, type ArtifactSnapshotV1, type ArtifactWriteV1 } from "../../../../../🔌️plugin/🗿️artifact-access/🟦️.ts";

/** 🪟️ One open program that holds a document. */
export type ShellArtifactInstanceV1 = Readonly<{ pluginId: string; instanceId: number; kind: string; name: string; spaceId: string; writable: boolean }>;

/** 🚪️ One kept document no program holds open. */
export type ShellArtifactClosedV1 = Readonly<{ documentId: string; kind: string; name: string; spaceId: string; writable: boolean }>;

/** 🌉️ What the shell host lends to the port. `open` opens a kept document in the background, `spawn` starts an unkept
 * one of a creatable kind, loading its program first when needed, that `keep` makes durable and `discard` drops, and each answers a string when it cannot, saying why;
 * `claim` names a spawned program's still empty document and `release` closes an opened one unless the person has taken
 * it over. `apply` answers `null` once the typed mutation is committed as transaction
 * `transactionId`, else the program's fault code; `subscribe` fires whenever that program's history moves. */
export type ShellArtifactBridgeV1 = Readonly<{
  instances(): readonly ShellArtifactInstanceV1[];
  closed(): readonly ShellArtifactClosedV1[];
  open(documentId: string): Promise<ShellArtifactInstanceV1 | string>;
  creatable(): readonly string[];
  spawn(kind: string, name: string): Promise<ShellArtifactInstanceV1 | string>;
  keep(instance: ShellArtifactInstanceV1, signal: AbortSignal): Promise<void>;
  discard(instance: ShellArtifactInstanceV1): Promise<void>;
  describe(instance: ShellArtifactInstanceV1): Promise<Readonly<Record<string, unknown>>>;
  title(kind: string): string;
  claim(instance: ShellArtifactInstanceV1, documentId: string): Promise<string | null>;
  release(instance: ShellArtifactInstanceV1): Promise<void>;
  identity(instance: ShellArtifactInstanceV1): Promise<Readonly<{ documentId: string; revision: string }> | null>;
  content(instance: ShellArtifactInstanceV1, checkpoint: string | undefined): Promise<unknown>;
  apply(instance: ShellArtifactInstanceV1, transactionId: string, mutation: Readonly<Record<string, unknown>>): Promise<string | null>;
  publish(instance: ShellArtifactInstanceV1): Promise<void>;
  subscribe(instance: ShellArtifactInstanceV1, changed: () => void): () => void;
}>;

/** 🏷️ The fault a program raises when its log already holds the transaction. */
export const SHELL_ARTIFACT_ALREADY_APPLIED_V1 = "transaction.already-applied";
/** 🏘️ How many background-opened programs stay resident once nothing holds them. */
export const SHELL_ARTIFACT_RESIDENT_V1 = 4;

/** 🧬️ The document id of the artifact a create under `mutationId` makes in `spaceId`, the same on every replica. */
export async function createdArtifactIdV1(spaceId: string, mutationId: string): Promise<string> {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(`${spaceId}\0${mutationId}`));
  return `artifact-${Array.from(new Uint8Array(digest, 0, 16), (byte) => byte.toString(16).padStart(2, "0")).join("")}`;
}

type Initial = Readonly<{ name: string; mutation: string; argument: string }>;

const INVALID_FAULTS: readonly string[] = ["transaction.unknown-mutation", "transaction.member-rejected"];

type Open = Readonly<{ instance: ShellArtifactInstanceV1; documentId: string; revision: string }>;

export function createShellArtifactAccessV1(bridge: ShellArtifactBridgeV1): ArtifactAccessPortV1 {
  const opened = async (instances: readonly ShellArtifactInstanceV1[]): Promise<readonly Open[]> => {
    const rows = await Promise.all(instances.map(async (instance) => {
      const identity = await bridge.identity(instance).catch(() => null);
      return identity === null ? null : { instance, ...identity };
    }));
    return rows.filter((row): row is Open => row !== null);
  };
  const held = async (artifactId: string): Promise<Open | undefined> => {
    const holders = (await opened(bridge.instances())).filter((row) => row.documentId === artifactId);
    return holders.find((row) => row.instance.writable) ?? holders[0];
  };
  const opening = new Map<string, Promise<Open | string>>();
  const resident = new Map<string, { instance: ShellArtifactInstanceV1; unsaved: boolean }>();
  const claims = new Map<string, number>();
  const closing = new Map<string, Promise<void>>();
  const trim = (): void => {
    for (const [documentId, entry] of resident) {
      if (resident.size <= SHELL_ARTIFACT_RESIDENT_V1) return;
      if (entry.unsaved || claims.has(documentId)) continue;
      resident.delete(documentId);
      closing.set(documentId, bridge.release(entry.instance).catch(() => {}).finally(() => closing.delete(documentId)));
    }
  };
  const hold = (documentId: string): (() => void) => {
    claims.set(documentId, (claims.get(documentId) ?? 0) + 1);
    const entry = resident.get(documentId);
    if (entry !== undefined) {
      resident.delete(documentId);
      resident.set(documentId, entry);
    }
    let dropped = false;
    return () => {
      if (dropped) return;
      dropped = true;
      const left = claims.get(documentId)! - 1;
      if (left > 0) claims.set(documentId, left);
      else claims.delete(documentId);
      trim();
    };
  };
  const find = async (artifactId: string): Promise<Open | string> => {
    await closing.get(artifactId);
    const holder = await held(artifactId);
    if (holder !== undefined) return holder;
    if (!bridge.closed().some((entry) => entry.documentId === artifactId)) return "closed";
    let pending = opening.get(artifactId);
    if (pending === undefined) {
      pending = bridge.open(artifactId).then(async (instance) => {
        if (typeof instance === "string") return instance;
        resident.set(artifactId, { instance, unsaved: false });
        return (await opened([instance]))[0] ?? "closed";
      }).finally(() => opening.delete(artifactId));
      opening.set(artifactId, pending);
    }
    return pending;
  };
  const snapshot = async (artifact: ArtifactReferenceV1, row: Open): Promise<ArtifactSnapshotV1> =>
    ({ artifact, revision: row.revision, content: await bridge.content(row.instance, artifact.pin === "live" ? undefined : artifact.pin.checkpoint) });
  let writing: Promise<unknown> = Promise.resolve();
  const commit = async (instance: ShellArtifactInstanceV1, write: ArtifactWriteV1): Promise<string | null> => bridge.apply(instance, write.mutationId, { ...write.inputs, mutation: write.mutation! });
  const refusal = (write: ArtifactWriteV1, fault: string): ArtifactAnswerV1 =>
    ({ mutationId: write.mutationId, artifactId: write.artifactId, code: INVALID_FAULTS.includes(fault) ? "invalid" : "conflict", reason: fault });
  const creation = async (instance: ShellArtifactInstanceV1, write: ArtifactWriteV1): Promise<readonly (readonly [string, Readonly<Record<string, unknown>>])[] | string> => {
    if (write.mutation !== undefined) return [[write.mutationId, { ...write.inputs, mutation: write.mutation }]];
    const names = Object.keys(write.inputs);
    if (names.length === 0) return [];
    const initial = (await bridge.describe(instance)).initial as readonly Initial[] | undefined ?? [];
    const unknown = names.find((name) => !initial.some((entry) => entry.name === name));
    if (unknown !== undefined) return `unknown-input:${unknown}`;
    return initial.filter((entry) => names.includes(entry.name)).map((entry) =>
      [`${write.mutationId}/${entry.name}`, { mutation: entry.mutation, [entry.argument]: write.inputs[entry.name] }] as const);
  };
  const create = async (write: ArtifactWriteV1, signal: AbortSignal): Promise<ArtifactAnswerV1> => {
    const { mutationId } = write;
    const artifactId = await createdArtifactIdV1("local", mutationId);
    const made = await held(artifactId);
    if (made !== undefined || bridge.closed().some((entry) => entry.documentId === artifactId)) return { mutationId, artifactId, duplicate: true };
    const instance = await bridge.spawn(write.kind!, write.name ?? write.kind!);
    if (typeof instance === "string") return { mutationId, code: "unavailable", reason: instance };
    let kept = false;
    try {
      const claimed = await bridge.claim(instance, artifactId);
      if (claimed !== null) return { mutationId, code: "unavailable", reason: claimed };
      const steps = await creation(instance, write);
      if (typeof steps === "string") return { mutationId, code: "invalid", reason: steps };
      for (const [transactionId, mutation] of steps) {
        const fault = await bridge.apply(instance, transactionId, mutation);
        if (fault !== null) return refusal(write, fault);
      }
      signal.throwIfAborted();
      await bridge.keep(instance, signal);
      kept = true;
      const identity = await bridge.identity(instance);
      if (identity === null) return { mutationId, code: "unavailable", reason: "create" };
      return { mutationId, artifactId, revision: identity.revision, duplicate: false };
    } finally {
      if (!kept) await bridge.discard(instance);
    }
  };
  const update = async (write: ArtifactWriteV1): Promise<ArtifactAnswerV1> => {
    const { mutationId, artifactId } = write;
    if (write.mutation === undefined) return { mutationId, artifactId, code: "invalid" };
    const release = hold(artifactId!);
    try {
      const row = await find(artifactId!);
      if (typeof row === "string") return { mutationId, artifactId, code: "unavailable", reason: row };
      if (!row.instance.writable) return { mutationId, artifactId, code: "missing-right" };
      const refused = await bridge.apply(row.instance, mutationId, { ...write.inputs, mutation: write.mutation });
      if (refused !== null && refused !== SHELL_ARTIFACT_ALREADY_APPLIED_V1) return refusal(write, refused);
      const entry = resident.get(artifactId!);
      if (refused === null || entry?.unsaved) {
        if (entry !== undefined) entry.unsaved = true;
        await bridge.publish(row.instance);
        if (entry !== undefined) entry.unsaved = false;
      }
      const revision = (await bridge.identity(row.instance))?.revision ?? row.revision;
      return { mutationId, artifactId, revision, duplicate: refused !== null };
    } finally {
      release();
    }
  };
  const describe = async (target: ArtifactTargetV1): Promise<unknown> => {
    const described = async (instance: ShellArtifactInstanceV1, kind: string, title: string) => ({ kind, title, ...(await bridge.describe(instance)) });
    if (target.artifact !== undefined) {
      const release = hold(target.artifact.artifactId);
      try {
        const row = await find(target.artifact.artifactId);
        if (typeof row === "string") throw new ArtifactAccessErrorV1("unavailable", row);
        return await described(row.instance, row.instance.kind, row.instance.name);
      } finally {
        release();
      }
    }
    const open = bridge.instances().find((instance) => instance.kind === target.kind && instance.writable);
    if (open !== undefined) return described(open, target.kind, bridge.title(target.kind));
    const spawned = await bridge.spawn(target.kind, bridge.title(target.kind));
    if (typeof spawned === "string") throw new ArtifactAccessErrorV1("unavailable", spawned);
    try {
      return await described(spawned, target.kind, bridge.title(target.kind));
    } finally {
      await bridge.discard(spawned);
    }
  };
  return {
    describe,
    kinds: async () => bridge.creatable(),
    async list(spaceId) {
      const rows = await opened(bridge.instances().filter((instance) => spaceId === undefined || instance.spaceId === spaceId));
      const entries = [...rows.map(({ instance, documentId }) => ({ ...instance, documentId })), ...bridge.closed().filter((entry) => spaceId === undefined || entry.spaceId === spaceId)];
      const seen = new Set<string>();
      return entries.filter((entry) => !seen.has(entry.documentId) && seen.add(entry.documentId) !== undefined).map((entry) =>
        ({ artifact: { $schema: "artifact", spaceId: entry.spaceId, artifactId: entry.documentId, kind: entry.kind, pin: "live" }, name: entry.name, writable: entry.writable }));
    },
    async read(artifact, changed) {
      const release = hold(artifact.artifactId);
      let row: Open;
      let first: ArtifactSnapshotV1;
      try {
        const found = await find(artifact.artifactId);
        if (typeof found === "string") throw new ArtifactAccessErrorV1("unavailable", found);
        row = found;
        first = await snapshot(artifact, row);
      } catch (error) {
        release();
        throw error;
      }
      if (changed === null || artifact.pin !== "live") {
        release();
        return { snapshot: first, stop() {} };
      }
      let revision = row.revision;
      let stopped = false;
      let reading = false;
      let again = false;
      const follow = async () => {
        if (reading) { again = true; return; }
        reading = true;
        do {
          again = false;
          const identity = await bridge.identity(row.instance).catch(() => null);
          if (stopped || identity === null || identity.documentId !== row.documentId || identity.revision === revision) continue;
          revision = identity.revision;
          const next = await snapshot(artifact, { ...row, revision }).catch(() => null);
          if (!stopped && next !== null) changed(next);
        } while (again && !stopped);
        reading = false;
      };
      const unsubscribe = bridge.subscribe(row.instance, () => void follow());
      void follow();
      return { snapshot: first, stop() { stopped = true; unsubscribe(); release(); } };
    },
    mayWrite: async (write) => write.op === "create" ||
      ((await held(write.artifactId!))?.instance.writable ?? bridge.closed().find((entry) => entry.documentId === write.artifactId)?.writable) !== false,
    write(writes, control) {
      const run = writing.then(async () => {
        const answers: ArtifactAnswerV1[] = [];
        for (const write of writes) {
          if (control.signal.aborted) break;
          answers.push(await (write.op === "create" ? create(write, control.signal) : update(write)).catch(() => ({ mutationId: write.mutationId, artifactId: write.artifactId, code: "unavailable" })));
          await control.progress(answers.length, writes.length);
        }
        return answers;
      });
      writing = run.catch(() => {});
      return run;
    },
  };
}
