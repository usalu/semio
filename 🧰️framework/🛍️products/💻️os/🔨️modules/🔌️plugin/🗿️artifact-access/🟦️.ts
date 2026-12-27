/** 🗿️ Guest access to other artifacts: a plugin publishes one typed request, the host checks the plugin's declared
 * capability and the acting person's right, runs it through an injected port and answers by dispatching the request's
 * response action.
 * @see ./🧬️schema/🔣️.json */
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export const ARTIFACT_REQUEST_TOPIC_V1: string = schema.const.topic;

export type ArtifactReferenceV1 = Readonly<{ $schema: "artifact"; spaceId: string; artifactId: string; kind: string; pin: "live" | Readonly<{ checkpoint: string }> }>;
export type ArtifactSnapshotV1 = Readonly<{ artifact: ArtifactReferenceV1; revision: string; content: unknown }>;
export type ArtifactWriteV1 = Readonly<{ op: "create" | "update"; mutationId: string; kind?: string; name?: string; spaceId?: string; artifactId?: string; mutation?: string; inputs: Readonly<Record<string, unknown>> }>;
export type ArtifactAnswerV1 = Readonly<{ mutationId: string; artifactId?: string; revision?: string; duplicate?: boolean; code?: string; reason?: string }>;
export type ArtifactEntryV1 = Readonly<{ artifact: ArtifactReferenceV1; name: string; writable: boolean }>;
/** 🎚️ What a long operation is given: `signal` ends it early, `opening` tells the requester that an artifact is being opened. */
export type ArtifactControlV1 = Readonly<{ signal: AbortSignal; opening(): Promise<void> }>;
export type ArtifactWriteControlV1 = ArtifactControlV1 & Readonly<{ progress(done: number, total: number): Promise<void> }>;

/** 🚫️ A refusal of the port that names its code and why, so the requester can show both. */
export class ArtifactAccessErrorV1 extends Error {
  readonly code: string;
  readonly reason: string;

  constructor(code: string, reason: string) {
    super(`${code}: ${reason}`);
    this.code = code;
    this.reason = reason;
    this.name = "ArtifactAccessErrorV1";
  }
}

/** 🔌️ The operations a composition root offers. Every read and listing is limited to what the acting person can see,
 * `write` is one transaction and keeps at most one mutation per `mutationId`. */
export type ArtifactAccessPortV1 = Readonly<{
  kinds(): Promise<readonly string[]>;
  list(spaceId: string | undefined): Promise<readonly unknown[]>;
  read(artifact: ArtifactReferenceV1, changed: ((snapshot: ArtifactSnapshotV1) => void) | null, control: ArtifactControlV1): Promise<Readonly<{ snapshot: ArtifactSnapshotV1; stop(): void }>>;
  mayWrite(write: ArtifactWriteV1): boolean | Promise<boolean>;
  describe(target: ArtifactTargetV1, control: ArtifactControlV1): Promise<unknown>;
  write(writes: readonly ArtifactWriteV1[], control: ArtifactWriteControlV1): Promise<readonly ArtifactAnswerV1[]>;
}>;

/** 🎯️ What a description is asked for: one artifact, or a kind about to be created. */
export type ArtifactTargetV1 = Readonly<{ artifact: ArtifactReferenceV1; kind?: undefined }> | Readonly<{ kind: string; artifact?: undefined }>;

type Request = Readonly<{ requestId: string; responseAction: string }> & (
  | Readonly<{ op: "kinds" }>
  | Readonly<{ op: "list"; spaceId?: string }>
  | (Readonly<{ op: "describe"; progress?: boolean }> & ArtifactTargetV1)
  | Readonly<{ op: "read"; artifact: ArtifactReferenceV1; watch?: boolean; progress?: boolean }>
  | Readonly<{ op: "unwatch"; watchId: string }>
  | Readonly<{ op: "write"; writes: readonly ArtifactWriteV1[]; progress?: boolean }>
  | Readonly<{ op: "cancel"; cancelId: string }>
);

/** 📬️ Delivers one answer to the requesting instance; `false` once that instance is gone. */
export type ArtifactReplyV1 = (action: string, args: Record<string, unknown>) => Promise<boolean>;

export type ArtifactAccessCallV1 = Readonly<{
  payload: ArrayLike<number>;
  owner: string;
  capabilities: readonly string[];
  port: ArtifactAccessPortV1 | undefined;
  watches: Map<string, () => void>;
  reply: ArtifactReplyV1;
}>;

const isRecord = (value: unknown): value is Record<string, unknown> => value !== null && typeof value === "object" && !Array.isArray(value);
const isId = (value: unknown): value is string => typeof value === "string" && value.length > 0 && value.length <= schema.$defs.id.maxLength;
const onlyKeys = (value: Record<string, unknown>, keys: readonly string[]) => Object.keys(value).every(key => keys.includes(key));

const flag = (value: unknown) => value === undefined || typeof value === "boolean";

function isReference(value: unknown): value is ArtifactReferenceV1 {
  if (!isRecord(value) || !onlyKeys(value, schema.$defs.reference.required)) return false;
  const pin = value.pin;
  return value.$schema === "artifact" && isId(value.spaceId) && isId(value.artifactId) && isId(value.kind) && (pin === "live" || (isRecord(pin) && onlyKeys(pin, ["checkpoint"]) && isId(pin.checkpoint)));
}

function isWrite(value: unknown): value is ArtifactWriteV1 {
  if (!isRecord(value) || !isId(value.mutationId) || !isRecord(value.inputs) || (value.op !== "create" && value.op !== "update")) return false;
  if ([value.kind, value.spaceId, value.artifactId, value.mutation].some(entry => entry !== undefined && !isId(entry)) || (value.name !== undefined && typeof value.name !== "string")) return false;
  return value.op === "create" ? isId(value.kind) : isId(value.artifactId);
}

/** 🔎️ The request a payload carries, or `null` when it is not exactly one. */
export function decodeArtifactRequestV1(payload: ArrayLike<number>): Request | null {
  if (payload.length > schema.const.maximumRequestBytes) return null;
  let value: unknown;
  try { value = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(Uint8Array.from(payload))); }
  catch { return null; }
  if (!isRecord(value) || !isId(value.requestId) || !isId(value.responseAction)) return null;
  const only = (...keys: string[]) => onlyKeys(value as Record<string, unknown>, ["requestId", "responseAction", "op", ...keys]);
  const valid = value.op === "kinds" ? only()
    : value.op === "list" ? only("spaceId") && (value.spaceId === undefined || isId(value.spaceId))
    : value.op === "describe" ? only("artifact", "kind", "progress") && flag(value.progress) && (value.artifact === undefined ? isId(value.kind) : value.kind === undefined && isReference(value.artifact))
    : value.op === "read" ? only("artifact", "watch", "progress") && isReference(value.artifact) && flag(value.watch) && flag(value.progress)
      : value.op === "unwatch" ? only("watchId") && isId(value.watchId)
        : value.op === "cancel" ? only("cancelId") && isId(value.cancelId)
          : value.op === "write" && only("writes", "progress") && flag(value.progress) && Array.isArray(value.writes) && value.writes.length > 0 && value.writes.length <= schema.const.maximumWrites && value.writes.every(isWrite);
  return valid ? (value as Request) : null;
}

/** 🧹️ Ends every watch and pending operation of the requesters `gone` names, releasing what they held. */
export function releaseArtifactWatchesV1(watches: Map<string, () => void>, gone: (owner: string) => boolean): void {
  for (const [key, stop] of watches) {
    if (!gone(key.slice(0, key.indexOf("\u0000")))) continue;
    watches.delete(key);
    stop();
  }
}

/** 🛂️ Answers one request. A request that cannot be decoded has nobody to answer and is reported as `false`. */
export async function answerArtifactRequestV1({ payload, owner, capabilities, port, watches, reply }: ArtifactAccessCallV1): Promise<boolean> {
  const request = decodeArtifactRequestV1(payload);
  if (request === null) return false;
  const { requestId, responseAction } = request;
  const succeed = (value: unknown) => reply(responseAction, { requestId, ok: true, value });
  const refuse = (code: string, reason?: string) => reply(responseAction, { requestId, ok: false, error: { code, ...(reason === undefined ? {} : { reason }) } });
  const right = request.op === "describe" && request.kind !== undefined ? schema.const.capabilities.write : schema.const.capabilities[request.op];
  if (!capabilities.includes(right)) { await refuse("capability"); return true; }
  if (port === undefined) { await refuse("unavailable"); return true; }
  const key = (watchId: string) => `${owner}\u0000${watchId}`;
  const stop = (watchId: string) => { watches.get(key(watchId))?.(); watches.delete(key(watchId)); };
  const controller = new AbortController();
  const running = () => controller.abort();
  const settle = () => { if (watches.get(key(requestId)) === running) watches.delete(key(requestId)); };
  const step = async (done: number, total: number, phase?: "opening") => {
    if ((request as { progress?: boolean }).progress === true && !(await reply(responseAction, { requestId, ok: true, progress: { done, total, ...(phase === undefined ? {} : { phase }) } }))) controller.abort();
  };
  const control: ArtifactControlV1 = { signal: controller.signal, opening: () => step(0, 1, "opening") };
  try {
    if (request.op === "kinds") await succeed(await port.kinds());
    else if (request.op === "list") await succeed(await port.list(request.spaceId));
    else if (request.op === "unwatch" || request.op === "cancel") { stop(request.op === "unwatch" ? request.watchId : request.cancelId); await succeed(null); }
    else if (request.op === "describe") {
      watches.set(key(requestId), running);
      const described = await port.describe(request.artifact === undefined ? { kind: request.kind } : { artifact: request.artifact }, control);
      if (!controller.signal.aborted) await succeed(described);
    } else if (request.op === "read") {
      stop(requestId);
      watches.set(key(requestId), running);
      const changed = request.watch === true ? (snapshot: ArtifactSnapshotV1) => void succeed(snapshot).then(alive => { if (!alive) stop(requestId); }) : null;
      const reading = await port.read(request.artifact, changed, control);
      if (controller.signal.aborted) reading.stop();
      else {
        if (changed === null) reading.stop(); else watches.set(key(requestId), reading.stop);
        if (!(await succeed(reading.snapshot))) stop(requestId);
      }
    } else {
      const permitted: ArtifactWriteV1[] = [];
      const refused: ArtifactAnswerV1[] = [];
      for (const write of request.writes) {
        if (await port.mayWrite(write)) permitted.push(write);
        else refused.push({ mutationId: write.mutationId, code: "missing-right" });
      }
      watches.set(key(requestId), running);
      let done = 0;
      const progress = (count: number, total: number) => { done = count; return step(count, total); };
      await succeed([...(permitted.length > 0 ? await port.write(permitted, { signal: controller.signal, progress, opening: () => step(done, permitted.length, "opening") }) : []), ...refused]);
    }
  } catch (error) {
    if (!controller.signal.aborted) {
      if (error instanceof ArtifactAccessErrorV1) await refuse(error.code, error.reason);
      else await refuse("unavailable");
    }
  } finally {
    if (request.op === "read" || request.op === "describe" || request.op === "write") settle();
  }
  return true;
}
