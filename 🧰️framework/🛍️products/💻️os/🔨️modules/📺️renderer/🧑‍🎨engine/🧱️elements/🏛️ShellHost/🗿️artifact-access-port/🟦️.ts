/** 🗄️ The shell's artifact access over the person's artifacts on this device: the programs it has open and the documents
 * its local catalog keeps. Every operation goes through the owning program's own document, typed mutations, validation
 * and event log; a closed document is first opened in the background. An update is one transaction named by the
 * requester's mutation id, and a create names its document by it, so a repeated id changes nothing on any replica. Only a
 * few background-opened local programs stay resident, the least recently used one leaving first. A closed artifact of a
 * hub space is held in a hub document session only while a request or a watch needs it, and until the hub has taken every
 * change made through it.
 * @see ../../../../../🔌️plugin/🗿️artifact-access/🟦️.ts */
import { ArtifactAccessErrorV1, type ArtifactTargetV1, type ArtifactAccessPortV1, type ArtifactAnswerV1, type ArtifactControlV1, type ArtifactReferenceV1, type ArtifactSnapshotV1, type ArtifactWriteV1 } from "../../../../../🔌️plugin/🗿️artifact-access/🟦️.ts";

import { creationProgressV1, CreationCancelledErrorV1, type CreationProgressV1 } from "../⏳️creation-progress/🟦️.ts";

/** 🪟️ One open program that holds a document. */
export type ShellArtifactInstanceV1 = Readonly<{ pluginId: string; instanceId: number; kind: string; name: string; spaceId: string; writable: boolean }>;

/** 🚪️ One kept document no program holds open. */
export type ShellArtifactClosedV1 = Readonly<{ documentId: string; kind: string; name: string; spaceId: string; writable: boolean }>;

/** 🛰️ The closed artifact of a hub space a session is opened for. */
export type ShellArtifactSharedV1 = Readonly<{ spaceId: string; artifactId: string; kind: string }>;

/** 🪆️ One composed child a document holds, with its content. */
export type ShellArtifactChildV1 = Readonly<{ slot: string; childId: string; value: unknown }>;

/** 🌉️ What the shell host lends to the port. `open` opens a kept document in the background, `spawn` starts an unkept
 * one of a creatable kind, loading its program first when needed, that `keep` makes durable and `discard` drops, and each answers a string when it cannot, saying why;
 * `claim` names a spawned program's still empty document and `release` closes an opened one unless the person has taken
 * it over. `openShared` opens a hub document session and answers why when it cannot (`offline` is worth another try),
 * `mayShare` is `false` for a space known to let this person only read, `unsent` is `true` while the hub has not taken
 * every change of that session and `pause` waits between two tries. `apply` answers `null` once the typed mutation is committed as transaction
 * `transactionId`, else the program's fault code; `publish` makes it durable, for a hub session waiting a bounded time for
 * the hub unless `signal` ends the wait; `subscribe` fires whenever that program's history or sync state moves. */
export type ShellArtifactBridgeV1 = Readonly<{
  instances(): readonly ShellArtifactInstanceV1[];
  closed(): readonly ShellArtifactClosedV1[];
  open(documentId: string): Promise<ShellArtifactInstanceV1 | string>;
  openShared(artifact: ShellArtifactSharedV1, signal: AbortSignal): Promise<ShellArtifactInstanceV1 | string>;
  mayShare(spaceId: string): boolean;
  unsent(instance: ShellArtifactInstanceV1): boolean;
  pause(milliseconds: number, signal: AbortSignal): Promise<void>;
  creatable(): readonly string[];
  spawn(kind: string, name: string): Promise<ShellArtifactInstanceV1 | string>;
  switching?(name: string): () => void;
  keep(instance: ShellArtifactInstanceV1, signal: AbortSignal, progress: (done: number) => void): Promise<void>;
  discard(instance: ShellArtifactInstanceV1): Promise<void>;
  describe(instance: ShellArtifactInstanceV1): Promise<Readonly<Record<string, unknown>>>;
  title(kind: string): string;
  claim(instance: ShellArtifactInstanceV1, documentId: string): Promise<string | null>;
  release(instance: ShellArtifactInstanceV1): Promise<void>;
  identity(instance: ShellArtifactInstanceV1): Promise<Readonly<{ documentId: string; revision: string }> | null>;
  content(instance: ShellArtifactInstanceV1, checkpoint: string | undefined): Promise<unknown>;
  children(instance: ShellArtifactInstanceV1): Promise<readonly ShellArtifactChildV1[]>;
  apply(instance: ShellArtifactInstanceV1, transactionId: string, mutation: Readonly<Record<string, unknown>>): Promise<string | null>;
  publish(instance: ShellArtifactInstanceV1, signal: AbortSignal): Promise<void>;
  subscribe(instance: ShellArtifactInstanceV1, changed: () => void): () => void;
}>;

/** 🏷️ The fault a program raises when its log already holds the transaction. */
export const SHELL_ARTIFACT_ALREADY_APPLIED_V1 = "transaction.already-applied";
/** 🏘️ How many background-opened programs stay resident once nothing holds them. */
export const SHELL_ARTIFACT_RESIDENT_V1 = 4;
/** ⏱️ The waits between the tries to open a hub session while the connection is gone. */
export const SHELL_ARTIFACT_RETRY_MILLISECONDS_V1: readonly number[] = [500, 1000, 2000, 4000];
/** 🏠️ The space of the artifacts this device keeps itself. */
const LOCAL = "local";

/** 🏠️ The address of a composed child, as descriptions and mutation names spell it: its slot, followed by `:<child id>`
 * only when the slot holds several. */
export function composedAddressV1(child: ShellArtifactChildV1, children: readonly ShellArtifactChildV1[]): string {
  return children.filter((other) => other.slot === child.slot).length === 1 ? child.slot : `${child.slot}:${child.childId}`;
}

/** 🪆️ A document with the members of every composed child beside its own, each named `<address>/<member>`. */
export function composedContentV1(content: unknown, children: readonly ShellArtifactChildV1[]): unknown {
  if (children.length === 0 || content === null || typeof content !== "object") return content;
  return Object.fromEntries([...Object.entries(content), ...children.flatMap((child) =>
    Object.entries(child.value !== null && typeof child.value === "object" ? child.value : {}).map(([member, value]) => [`${composedAddressV1(child, children)}/${member}`, value]))]);
}

/** 🔖️ The revision a reader compares: the document's own, extended by a digest of its composed children, whose changes the
 * document's revision does not count. */
export async function composedRevisionV1(revision: string, children: readonly ShellArtifactChildV1[]): Promise<string> {
  if (children.length === 0) return revision;
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(JSON.stringify(children)));
  return `${revision}:${Array.from(new Uint8Array(digest, 0, 8), (byte) => byte.toString(16).padStart(2, "0")).join("")}`;
}

/** 🧬️ The document id of the artifact a create under `mutationId` makes in `spaceId`, the same on every replica. */
export async function createdArtifactIdV1(spaceId: string, mutationId: string): Promise<string> {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(`${spaceId}\0${mutationId}`));
  return `artifact-${Array.from(new Uint8Array(digest, 0, 16), (byte) => byte.toString(16).padStart(2, "0")).join("")}`;
}

type Initial = Readonly<{ name: string; mutation: string; argument: string }>;

const INVALID_FAULTS: readonly string[] = ["transaction.unknown-mutation", "transaction.member-rejected"];

const KEEP_STEPS = 5;
const CREATION_STEPS = 2 + KEEP_STEPS;

type Open = Readonly<{ instance: ShellArtifactInstanceV1; documentId: string; revision: string }>;

export function createShellArtifactAccessV1(bridge: ShellArtifactBridgeV1, creations: CreationProgressV1 = creationProgressV1): ArtifactAccessPortV1 {
  const opened = async (instances: readonly ShellArtifactInstanceV1[]): Promise<readonly Open[]> => {
    const rows = await Promise.all(instances.map(async (instance) => {
      const identity = await bridge.identity(instance).catch(() => null);
      return identity === null ? null : { instance, ...identity };
    }));
    return rows.filter((row): row is Open => row !== null);
  };
  const keyOf = (spaceId: string | undefined, artifactId: string) => `${spaceId ?? LOCAL}\u0000${artifactId}`;
  const held = async (spaceId: string | undefined, artifactId: string): Promise<Open | undefined> => {
    const holders = (await opened(bridge.instances())).filter((row) => row.documentId === artifactId && (spaceId === undefined || row.instance.spaceId === spaceId));
    return holders.find((row) => row.instance.writable) ?? holders[0];
  };
  type Resident = { instance: ShellArtifactInstanceV1; unsaved: boolean; shared: boolean; unwatch?: () => void };
  type Opening = { result: Promise<Open | string>; waiting: number; controller: AbortController };
  const opening = new Map<string, Opening>();
  const resident = new Map<string, Resident>();
  const claims = new Map<string, number>();
  const closing = new Map<string, Promise<void>>();
  const leave = (key: string, entry: Resident): void => {
    resident.delete(key);
    entry.unwatch?.();
    closing.set(key, bridge.release(entry.instance).catch(() => {}).finally(() => closing.delete(key)));
  };
  const trim = (): void => {
    let local = [...resident.values()].filter((entry) => !entry.shared).length;
    for (const [key, entry] of resident) {
      if (entry.unsaved || claims.has(key)) continue;
      if (!entry.shared) {
        if (local <= SHELL_ARTIFACT_RESIDENT_V1) continue;
        local -= 1;
        leave(key, entry);
      } else if (!bridge.unsent(entry.instance)) leave(key, entry);
      else entry.unwatch ??= bridge.subscribe(entry.instance, () => { if (!bridge.unsent(entry.instance)) trim(); });
    }
  };
  const hold = (spaceId: string | undefined, artifactId: string): (() => void) => {
    const key = keyOf(spaceId, artifactId);
    claims.set(key, (claims.get(key) ?? 0) + 1);
    const entry = resident.get(key);
    if (entry !== undefined) {
      resident.delete(key);
      resident.set(key, entry);
    }
    let dropped = false;
    return () => {
      if (dropped) return;
      dropped = true;
      const left = claims.get(key)! - 1;
      if (left > 0) claims.set(key, left);
      else claims.delete(key);
      trim();
    };
  };
  const connect = async (artifact: ShellArtifactSharedV1, signal: AbortSignal): Promise<ShellArtifactInstanceV1 | string> => {
    for (let attempt = 0; ; attempt++) {
      const instance = await bridge.openShared(artifact, signal);
      if (instance !== "offline" || attempt >= SHELL_ARTIFACT_RETRY_MILLISECONDS_V1.length) return instance;
      await bridge.pause(SHELL_ARTIFACT_RETRY_MILLISECONDS_V1[attempt]!, signal);
      signal.throwIfAborted();
    }
  };
  const start = (key: string, shared: boolean, open: (signal: AbortSignal) => Promise<ShellArtifactInstanceV1 | string>): Opening => {
    const controller = new AbortController();
    const entry: Opening = { waiting: 0, controller, result: Promise.resolve("") };
    entry.result = open(controller.signal).then(async (instance) => {
      if (typeof instance === "string") return instance;
      resident.set(key, { instance, unsaved: false, shared });
      const row = (await opened([instance]))[0] ?? (shared ? "session" : "closed");
      if (!claims.has(key)) trim();
      return row;
    }).finally(() => opening.delete(key));
    opening.set(key, entry);
    return entry;
  };
  const find = async (spaceId: string | undefined, artifactId: string, kind: string | undefined, control: ArtifactControlV1): Promise<Open | string> => {
    const key = keyOf(spaceId, artifactId);
    await closing.get(key);
    const holder = await held(spaceId, artifactId);
    if (holder !== undefined) return holder;
    const shared = spaceId !== undefined && spaceId !== LOCAL;
    if (shared ? kind === undefined : !bridge.closed().some((entry) => entry.documentId === artifactId)) return "closed";
    await control.opening();
    control.signal.throwIfAborted();
    const pending = opening.get(key) ?? start(key, shared, (signal) => shared ? connect({ spaceId, artifactId, kind: kind! }, signal) : bridge.open(artifactId));
    pending.waiting += 1;
    let abort!: () => void;
    const aborted = new Promise<never>((_, reject) => { abort = () => reject(control.signal.reason); });
    control.signal.addEventListener("abort", abort, { once: true });
    try {
      return await Promise.race([pending.result, aborted]);
    } finally {
      control.signal.removeEventListener("abort", abort);
      pending.waiting -= 1;
      if (pending.waiting === 0 && control.signal.aborted) pending.controller.abort();
    }
  };
  const revisionOf = async (instance: ShellArtifactInstanceV1, revision: string): Promise<string> => composedRevisionV1(revision, await bridge.children(instance));
  const snapshot = async (artifact: ArtifactReferenceV1, row: Open): Promise<ArtifactSnapshotV1> => {
    if (artifact.pin !== "live") return { artifact, revision: row.revision, content: await bridge.content(row.instance, artifact.pin.checkpoint) };
    const children = await bridge.children(row.instance);
    return { artifact, revision: await composedRevisionV1(row.revision, children), content: composedContentV1(await bridge.content(row.instance, undefined), children) };
  };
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
  const make = async (write: ArtifactWriteV1, signal: AbortSignal, step: (done: number) => void): Promise<ArtifactAnswerV1> => {
    const { mutationId } = write;
    const artifactId = await createdArtifactIdV1("local", mutationId);
    const made = await held(LOCAL, artifactId);
    if (made !== undefined || bridge.closed().some((entry) => entry.documentId === artifactId)) return { mutationId, artifactId, duplicate: true };
    const instance = await bridge.spawn(write.kind!, write.name ?? write.kind!);
    if (typeof instance === "string") return { mutationId, code: "unavailable", reason: instance };
    let kept = false;
    try {
      step(1);
      signal.throwIfAborted();
      const claimed = await bridge.claim(instance, artifactId);
      if (claimed !== null) return { mutationId, code: "unavailable", reason: claimed };
      const steps = await creation(instance, write);
      if (typeof steps === "string") return { mutationId, code: "invalid", reason: steps };
      for (const [transactionId, mutation] of steps) {
        const fault = await bridge.apply(instance, transactionId, mutation);
        if (fault !== null) return refusal(write, fault);
      }
      step(2);
      signal.throwIfAborted();
      await bridge.keep(instance, signal, (done) => step(2 + done));
      kept = true;
      const identity = await bridge.identity(instance);
      if (identity === null) return { mutationId, code: "unavailable", reason: "create" };
      return { mutationId, artifactId, revision: await revisionOf(instance, identity.revision), duplicate: false };
    } finally {
      if (!kept) await bridge.discard(instance);
    }
  };
  const create = (write: ArtifactWriteV1, signal: AbortSignal): Promise<ArtifactAnswerV1> => {
    const name = write.name ?? bridge.title(write.kind!), switched = bridge.switching?.(name);
    return creations.run(name, CREATION_STEPS, signal, (either, step) => make(write, either, step)).catch((error: unknown): ArtifactAnswerV1 => {
      if (error instanceof CreationCancelledErrorV1) return { mutationId: write.mutationId, code: "cancelled" };
      throw error;
    }).finally(switched);
  };
  const update = async (write: ArtifactWriteV1, control: ArtifactControlV1): Promise<ArtifactAnswerV1> => {
    const { mutationId, artifactId } = write;
    if (write.mutation === undefined) return { mutationId, artifactId, code: "invalid" };
    const release = hold(write.spaceId, artifactId!);
    try {
      const row = await find(write.spaceId, artifactId!, write.kind, control);
      if (typeof row === "string") return { mutationId, artifactId, code: "unavailable", reason: row };
      if (!row.instance.writable) return { mutationId, artifactId, code: "missing-right" };
      const refused = await bridge.apply(row.instance, mutationId, { ...write.inputs, mutation: write.mutation });
      if (refused !== null && refused !== SHELL_ARTIFACT_ALREADY_APPLIED_V1) return refusal(write, refused);
      const entry = resident.get(keyOf(write.spaceId, artifactId!));
      if (refused === null || entry?.unsaved) {
        if (entry !== undefined) entry.unsaved = true;
        await bridge.publish(row.instance, control.signal);
        if (entry !== undefined) entry.unsaved = false;
      }
      const revision = await revisionOf(row.instance, (await bridge.identity(row.instance))?.revision ?? row.revision);
      return { mutationId, artifactId, revision, duplicate: refused !== null };
    } finally {
      release();
    }
  };
  const describe = async (target: ArtifactTargetV1, control: ArtifactControlV1): Promise<unknown> => {
    const described = async (instance: ShellArtifactInstanceV1, kind: string, title: string) => ({ kind, title, ...(await bridge.describe(instance)) });
    if (target.artifact !== undefined) {
      const { spaceId, artifactId, kind } = target.artifact;
      const release = hold(spaceId, artifactId);
      try {
        const row = await find(spaceId, artifactId, kind, control);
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
    async read(artifact, changed, control) {
      const release = hold(artifact.spaceId, artifact.artifactId);
      let row: Open;
      let first: ArtifactSnapshotV1;
      try {
        const found = await find(artifact.spaceId, artifact.artifactId, artifact.kind, control);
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
      let revision = first.revision;
      let stopped = false;
      let reading = false;
      let again = false;
      const follow = async () => {
        if (reading) { again = true; return; }
        reading = true;
        do {
          again = false;
          const identity = await bridge.identity(row.instance).catch(() => null);
          if (stopped || identity === null || identity.documentId !== row.documentId) continue;
          const next = await snapshot(artifact, { ...row, revision: identity.revision }).catch(() => null);
          if (stopped || next === null || next.revision === revision) continue;
          revision = next.revision;
          changed(next);
        } while (again && !stopped);
        reading = false;
      };
      const unsubscribe = bridge.subscribe(row.instance, () => void follow());
      void follow();
      return { snapshot: first, stop() { stopped = true; unsubscribe(); release(); } };
    },
    mayWrite: async (write) => {
      if (write.op === "create") return true;
      const holder = await held(write.spaceId, write.artifactId!);
      if (holder !== undefined) return holder.instance.writable;
      if (write.spaceId !== undefined && write.spaceId !== LOCAL) return bridge.mayShare(write.spaceId);
      return bridge.closed().find((entry) => entry.documentId === write.artifactId)?.writable !== false;
    },
    write(writes, control) {
      const run = writing.then(async () => {
        const answers: ArtifactAnswerV1[] = [];
        const releases = writes.filter((write) => write.op === "update").map((write) => hold(write.spaceId, write.artifactId!));
        try {
          for (const write of writes) {
            if (control.signal.aborted) break;
            const answer = await (write.op === "create" ? create(write, control.signal) : update(write, control)).catch(() => control.signal.aborted ? null : { mutationId: write.mutationId, artifactId: write.artifactId, code: "unavailable" });
            if (answer === null) break;
            answers.push(answer);
            await control.progress(answers.length, writes.length);
          }
          return answers;
        } finally {
          for (const release of releases) release();
        }
      });
      writing = run.catch(() => {});
      return run;
    },
  };
}
