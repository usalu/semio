/** 🪢️ Holds one immutable draft until its exact actor-issued source request arrives. */
import type { SignedOriginalMediaLoan } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { OriginalMediaRequest } from "./original-media-wire.ts";
import type { OriginalTextSource } from "./original-text-source.ts";
import type { ShellDialogOriginV1 } from "../../🏛️ShellHost/🗨️dialog-origin/🟦️.ts";

type DraftRequest = OriginalMediaRequest & Pick<SignedOriginalMediaLoan, "source">;
type Owner = Readonly<{ active: boolean; identity: Readonly<{ pluginId: string; appId: string; sessionInstanceId: number; runtimeKey: string; clientInstanceId: string }>; subscribeRetirement(listener: () => void): () => void }>;
type Capture = Readonly<{ owner: Owner; controllerId: string; scope: string; token: object; path: string; revision: string; text: string; current(): boolean }>;
type Entry = Capture & { key: string; claimed: boolean; closed: boolean; signed?: Readonly<{ actionSequence: number; request: string; spaceId: string }> };
const pending = new Map<string, Entry>();
const MAXIMUM_PENDING = 256;
const hex = (value: string): string | undefined => {
  if (!/^(0|[1-9][0-9]{0,19})$/.test(value)) return undefined;
  const number = BigInt(value);
  return number <= 0xffffffffffffffffn ? number.toString(16).padStart(16, "0") : undefined;
};
const keyOf = (plugin: string, app: string, instance: number, operation: string, generation: string) => JSON.stringify([plugin, app, instance, operation, generation]);
const signedRequestKey = (request: DraftRequest) => JSON.stringify([request.kind, request.maximumFileBytes, request.loan.operationId, request.loan.generation, request.loan.instanceId, request.loan.documentId, request.loan.baseRevision, request.source?.kind, request.source?.publicationRevision, request.source?.destinationDigest]);
const ownsOrigin = (capture: Capture, origin: ShellDialogOriginV1 | null) => !!origin?.document?.scope && origin.pluginId === capture.owner.identity.pluginId && origin.appId === capture.owner.identity.appId && origin.sessionInstanceId === capture.owner.identity.sessionInstanceId && origin.controllerId === capture.controllerId && origin.document.runtimeKey === capture.owner.identity.runtimeKey && origin.document.clientInstanceId === capture.owner.identity.clientInstanceId;
const live = (entry: Entry) => !entry.closed && entry.owner.active && entry.current() && pending.get(entry.key) === entry;

/** 📮️ Captures the draft value and binds only the first exact admitted operation. */
export function captureOriginalTextDraftV1(input: Capture): Readonly<{ bind(operation: Readonly<{ operationId: string; generation: string }>): boolean; bindSigned(request: DraftRequest, origin: ShellDialogOriginV1 | null, actionSequence: number): boolean; close(): void }> {
  const captured: Capture = Object.freeze({ ...input });
  const owner = captured.owner;
  if (!owner.active || !captured.current() || !captured.scope || !captured.controllerId || !captured.path || new TextEncoder().encode(captured.path).length > 1024 || hex(captured.revision) === undefined) throw Error("original-media.invalid-draft-capture");
  let entry: Entry | undefined;
  let closed = false;
  let unsubscribe = () => {};
  const close = () => {
    if (closed) return;
    closed = true;
    unsubscribe();
    if (entry) { entry.closed = true; if (pending.get(entry.key) === entry) pending.delete(entry.key); }
  };
  unsubscribe = owner.subscribeRetirement(close);
  return { bind(operation) {
    if (closed || entry || !owner.active || !captured.current() || pending.size >= MAXIMUM_PENDING) return false;
    const operationId = hex(operation.operationId), generation = hex(operation.generation);
    if (!operationId || !generation) return false;
    const key = keyOf(owner.identity.pluginId, owner.identity.appId, owner.identity.sessionInstanceId, operationId, generation);
    if (pending.has(key)) return false;
    entry = { ...captured, key, claimed: false, closed: false };
    pending.set(key, entry);
    return true;
  }, bindSigned(request, origin, actionSequence) {
    if (closed || entry || !owner.active || !captured.current() || pending.size >= MAXIMUM_PENDING || !ownsOrigin(captured, origin) || !origin?.document?.scope || !Number.isSafeInteger(actionSequence) || actionSequence < 1 || request.loan.instanceId !== 0 || request.loan.documentId !== origin.document.scope.documentId || request.source?.kind !== "text-draft" || request.source.publicationRevision !== captured.revision || request.loan.baseRevision.slice(0, 16) !== hex(captured.revision) || !/^[0-9a-f]{16}$/.test(request.loan.operationId) || !/^[0-9a-f]{16}$/.test(request.loan.generation)) return false;
    const key = keyOf(owner.identity.pluginId, owner.identity.appId, owner.identity.sessionInstanceId, request.loan.operationId, request.loan.generation);
    if (pending.has(key)) return false;
    entry = { ...captured, key, claimed: false, closed: false, signed: { actionSequence, request: signedRequestKey(request), spaceId: origin.document.scope.spaceId } };
    pending.set(key, entry);
    return true;
  }, close };
}

/** 🔐️ Matches a live pending token to the actor's exact document, revision and destination. */
export async function claimOriginalTextDraftV1(request: DraftRequest, origin: ShellDialogOriginV1 | null, authority?: Readonly<{ kind: "signed"; actionSequence: number }>): Promise<Readonly<{ source: OriginalTextSource; current(): boolean }> | undefined> {
  if (!origin || !request.source || !origin.document?.scope) return undefined;
  const { loan, source } = request;
  const entry = pending.get(keyOf(origin.pluginId, origin.appId, origin.sessionInstanceId, loan.operationId, loan.generation));
  if (!entry || entry.claimed || !live(entry) || source.kind !== "text-draft" ||
      !ownsOrigin(entry, origin) || (entry.signed ? authority?.kind !== "signed" || authority.actionSequence !== entry.signed.actionSequence || origin.document.scope.spaceId !== entry.signed.spaceId || loan.instanceId !== 0 || signedRequestKey(request) !== entry.signed.request : authority !== undefined || loan.instanceId !== origin.sessionInstanceId) ||
      origin.document.runtimeKey !== entry.owner.identity.runtimeKey || origin.document.clientInstanceId !== entry.owner.identity.clientInstanceId ||
      origin.document.scope.documentId !== loan.documentId || source.publicationRevision !== entry.revision ||
      BigInt("0x" + loan.baseRevision.slice(0, 16)).toString() !== entry.revision) return undefined;
  entry.claimed = true;
  const bytes = new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(entry.path)));
  const digest = Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join("");
  if (!live(entry) || digest !== source.destinationDigest) return undefined;
  return { source: Object.freeze({ kind: "text", name: "hourly-comfort.json", type: "application/json", text: entry.text }), current: () => live(entry) };
}
