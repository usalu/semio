import type { LocalInteractionCapture } from "@semio-tech/framework/replication";
import { parseResolvedPluginViewState, type ResolvedPluginViewState } from "../../🛂️manifest/🟦️.ts";
/** 🐚️ The shell bank of the live artifact route's payload codec — the TypeScript twin of
 * `🐚️channel/🦀️.rs`.
 *
 * The bridge frame envelope (`🧵️bridge/🟦️.ts`) carries `AppCommand.command` and each
 * `AppFrames.frames[i]` as opaque bytes. THIS module is what those bytes mean: the versioned JSON
 * contract the gateway and the shell must agree on for an MCP client's `action_invoke`,
 * `history_undo`, `transaction_*`, `artifact_snapshot` and `artifact_export` to execute inside the
 * shell the human is looking at instead of inside the gateway's own headless interpreter.
 *
 * Both banks are tested against the SAME fixture file (`🐚️channel/🧫️fixtures/🗿️app-payloads.json`),
 * the way `🧵️bridge`'s own 23 frame fixtures already pin the envelope: a drift in either direction
 * is a red test here and there, never a silently-dropped mutation at runtime. */

//#region 🔖️Version
/** 🏷️ The payload contract version. A payload declaring anything else is refused by name — the two
 * banks ship in one repository but not necessarily in one build (a staged gateway binary can be
 * older than the served shell; that exact skew is what `📓️m7`'s §5.1(i) cost a session). */
export const SHELL_CHANNEL_PAYLOAD_VERSION = 1;
//#endregion 🔖️Version

//#region 🔖️Base64
const BASE64_ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/** 🔤️ Standard base64 with padding — byte-identical to `🐚️channel/🦀️.rs`'s `encode_base64`, and
 * written out rather than delegated to `btoa` so the two banks share one definition that also works
 * outside a browser (the shell runs under vitest and under a headless worker too). */
export function encodeChannelBase64(bytes: Uint8Array): string {
  let out = "";
  for (let at = 0; at < bytes.length; at += 3) {
    const b0 = bytes[at] ?? 0;
    const b1 = bytes[at + 1] ?? 0;
    const b2 = bytes[at + 2] ?? 0;
    const remaining = bytes.length - at;
    out += BASE64_ALPHABET[b0 >> 2];
    out += BASE64_ALPHABET[((b0 & 0x03) << 4) | (b1 >> 4)];
    out += remaining > 1 ? BASE64_ALPHABET[((b1 & 0x0f) << 2) | (b2 >> 6)] : "=";
    out += remaining > 2 ? BASE64_ALPHABET[b2 & 0x3f] : "=";
  }
  return out;
}

/** 🔡️ Total inverse of {@link encodeChannelBase64} — `null` for anything malformed, never a partial
 * decode: these bytes come from another process. */
export function decodeChannelBase64(text: string): Uint8Array | null {
  if (text.length % 4 !== 0) return null;
  const out: number[] = [];
  for (let at = 0; at < text.length; at += 4) {
    const quad:[number,number,number,number] = [0, 0, 0, 0];
    let padding = 0;
    for (let index = 0; index < 4; index += 1) {
      const symbol = text[at + index] ?? "";
      if (symbol === "=") {
        if (index < 2) return null;
        padding += 1;
        continue;
      }
      if (padding > 0) return null;
      const position = BASE64_ALPHABET.indexOf(symbol);
      if (position < 0) return null;
      quad[index] = position;
    }
    const triple = (quad[0] << 18) | (quad[1] << 12) | (quad[2] << 6) | quad[3];
    out.push((triple >> 16) & 0xff);
    if (padding < 2) out.push((triple >> 8) & 0xff);
    if (padding < 1) out.push(triple & 0xff);
  }
  return Uint8Array.from(out);
}
//#endregion 🔖️Base64

//#region 🔖️Types
/** 📦️ One op payload set split by store lane — the shell never inspects an individual op, it
 * carries them back verbatim, exactly as the gateway's own `PreparedOps` contract requires. */
export type ShellPreparedOpsV1 = {
  readonly document: readonly Uint8Array[];
  readonly config: readonly Uint8Array[];
  readonly draft: readonly Uint8Array[];
};

export const EMPTY_PREPARED_OPS: ShellPreparedOpsV1 = { document: [], config: [], draft: [] };

/** ✍️ Who is mutating. The shell stamps the agent as its own actor so the edit is attributable in
 * the human's history rather than looking like something they did themselves. */
export type ShellMutationOriginV1 = { readonly kind: "agent"; readonly principal: string; readonly invocationId: string };

/** 🪪️ The owner of an owner-bound call. */
export type ShellWindowOwnerV1 = Readonly<{ ownerPluginId?: string; ownerWindowId?: string; ownerArtifactRef?: string }>;

/** 📤️ Every command the gateway may send down the live artifact route. */
export type ShellAppCommandV1 =
  | ({ readonly kind: "readHistory" } & ShellWindowOwnerV1)
  | { readonly kind: "frameworkHistory"; readonly action: { readonly kind: "createAlternative"; readonly name: string } | { readonly kind: "commitCheckpoint"; readonly message: string | null } }
  | ({ readonly kind: "readArtifact" } & ShellWindowOwnerV1)
  | { readonly kind: "readChildHeads" }
  | ({ readonly kind: "readLocalInteraction" } & ShellWindowOwnerV1)
  | { readonly kind: "readViewState" | "readConfigState" | "readDraftState" | "readWindowConfigState" }
  | { readonly kind: "viewRun"; readonly capabilityId: string; readonly input: unknown }
  | { readonly kind: "viewRun"; readonly modeId: string }
  | { readonly kind: "readHistoryPatch" | "readConflictState" }
  | { readonly kind: "historyVerb"; readonly verb: string; readonly args: Readonly<Record<string, unknown>> }
  | { readonly kind: "readDecodedState" | "readSnapshotPack"; readonly query: unknown }
  | { readonly kind: "resolveConflict"; readonly conflictId: string; readonly resolution: number }
  | { readonly kind: "setMergePolicy"; readonly policy: number }
  | ({ readonly kind: "pureCommand"; readonly capabilityId: string; readonly input: unknown; readonly context?: ResolvedPluginViewState | null } & ShellWindowOwnerV1)
  | { readonly kind: "transactionPrepare"; readonly txnId: string; readonly ops: ShellPreparedOpsV1; readonly origin: ShellMutationOriginV1 }
  | { readonly kind: "transactionCommit"; readonly txnId: string }
  | { readonly kind: "approveReplacement"; readonly txnId: string }
  | { readonly kind: "transactionRollback"; readonly txnId: string }
  | { readonly kind: "transactionUndo"; readonly groupId: string }
  | { readonly kind: "transactionRedo"; readonly groupId: string }
  | { readonly kind: "exportMedia"; readonly port: string; readonly document: Uint8Array; readonly documentSpr: Uint8Array }
  /** 🛑️ The gateway gave up on `cancelSeq` (its own wall budget expired). Cooperative: the shell
   * stops working on that command rather than committing an edit nobody is waiting for. */
  | { readonly kind: "cancel"; readonly cancelSeq: bigint };

/** 📥️ Every reply the shell may answer with. `error` is a COMMAND-level refusal carrying the
 * gateway's own fault-code vocabulary; there is no "no answer" — silence is the one outcome this
 * protocol never permits, because it costs the agent its whole wall budget. */
export type ShellAppFrameV1 =
  | { readonly kind: "historySnapshot"; readonly artifactId: string; readonly headEditId: string; readonly cursor: string }
  | { readonly kind: "emit"; readonly ops: ShellPreparedOpsV1; readonly warnings: readonly string[]; readonly output?: unknown }
  | { readonly kind: "transactionPrepared"; readonly txnId: string }
  | { readonly kind: "transactionCommitted"; readonly txnId: string; readonly editId: string; readonly output?: unknown; readonly followUp?: boolean }
  | { readonly kind: "transactionRolledBack"; readonly txnId: string }
  | { readonly kind: "transactionUndone"; readonly groupId: string }
  | { readonly kind: "transactionRedone"; readonly groupId: string }
  | { readonly kind: "localInteraction"; readonly capture: LocalInteractionCapture }
  | { readonly kind: "state"; readonly state: unknown }
  | { readonly kind: "artifact"; readonly pack: Uint8Array; readonly spr: Uint8Array }
  | { readonly kind: "childHeads"; readonly members: readonly { readonly key: string; readonly pack: Uint8Array }[] }
  | { readonly kind: "snapshotPack"; readonly pack: Uint8Array }
  | { readonly kind: "exported"; readonly port: string; readonly descriptor: Uint8Array; readonly data: Uint8Array }
  | { readonly kind: "error"; readonly code: string; readonly message: string };

/** ⚠️ The fault codes the gateway's own `map_fault` recognises. Anything else becomes an opaque
 * `INTERNAL` on the agent's side, so a shell that wants to be understood answers one of these. */
/** 🔭️ Marks a prepared run that will replace the whole document, so the gateway asks for exactly that, once. */
export const LIVE_REPLACEMENT_WARNING_V1 = "notice: this run replaces the whole document and its history for good";

export type ShellAppFaultCode = "viewer.read-only" | "capability-denied" | "app.command.rejected" | "transaction.generation-mismatch" | "transaction.instance-busy" | "budget.exceeded" | "capability.not-found" | "plugin.unavailable" | "channel.not-wired" | "approval.required";

export function shellAppFault(code: ShellAppFaultCode, message: string): ShellAppFrameV1 {
  return { kind: "error", code, message };
}
//#endregion 🔖️Types

//#region 🔖️Codec
function lanes(value: unknown): readonly Uint8Array[] {
  if (value === undefined || value === null) return [];
  if (!Array.isArray(value)) throw new Error("prepared-ops lane is not an array");
  return value.map((entry) => {
    const decoded = typeof entry === "string" ? decodeChannelBase64(entry) : null;
    if (decoded === null) throw new Error("prepared-ops lane entry is not base64");
    return decoded;
  });
}

function requireString(record: Record<string, unknown>, key: string): string {
  const value = record[key];
  if (typeof value !== "string") throw new Error(`shell AppCommand payload is missing the string field \`${key}\``);
  return value;
}

function requireOrdinal(record: Record<string, unknown>, key: string, maximum: number): number {
  const value = record[key];
  if (!Number.isInteger(value) || (value as number) < 0 || (value as number) > maximum) throw new Error(`shell AppCommand payload field \`${key}\` is not an ordinal up to ${maximum}`);
  return value as number;
}

function requireBytes(record: Record<string, unknown>, key: string): Uint8Array {
  const value = record[key];
  const decoded = typeof value === "string" ? decodeChannelBase64(value) : null;
  if (decoded === null) throw new Error(`shell AppCommand payload field \`${key}\` is not base64`);
  return decoded;
}

/** 🪪️ The plugin, window and artifact an owner-bound call names: all three, or none for the shell to refuse. */
function windowOwner(record: Record<string, unknown>): ShellWindowOwnerV1 {
  const keys = ["ownerPluginId", "ownerWindowId", "ownerArtifactRef"] as const;
  if (!keys.some(key => Object.hasOwn(record, key))) return {};
  const [ownerPluginId, ownerWindowId, ownerArtifactRef] = keys.map(key => requireString(record, key));
  if (!ownerPluginId.trim() || !ownerWindowId.trim() || !ownerArtifactRef.trim()) throw new Error("Invalid window owner");
  return { ownerPluginId, ownerWindowId, ownerArtifactRef };
}

/** 📥️ Decodes one `GatewayToShell.appCommand` payload. Throws with a named reason on anything
 * malformed — the caller turns that into an `error` frame so the agent learns WHY rather than
 * timing out. */
export function decodeShellAppCommand(bytes: Uint8Array): ShellAppCommandV1 {
  const parsed: unknown = JSON.parse(new TextDecoder("utf-8").decode(bytes));
  if (typeof parsed !== "object" || parsed === null || Array.isArray(parsed)) throw new Error("shell AppCommand payload is not a JSON object");
  const record = parsed as Record<string, unknown>;
  const version = record.version;
  if (version !== SHELL_CHANNEL_PAYLOAD_VERSION) throw new Error(`shell AppCommand payload declares codec version ${String(version)}, this shell speaks ${SHELL_CHANNEL_PAYLOAD_VERSION}`);
  const kind = record.kind;
  switch (kind) {
    case "readHistory":
      return { kind: "readHistory", ...windowOwner(record) };
    case "frameworkHistory": {
      const action = record.action;
      if (!action || typeof action !== "object" || Array.isArray(action)) throw new Error("Missing framework history action");
      const fields = action as Record<string, unknown>;
      if (fields.kind === "commitCheckpoint") {
        if (fields.message != null && typeof fields.message !== "string") throw new Error("Invalid checkpoint message");
        return { kind, action: { kind: fields.kind, message: fields.message == null ? null : fields.message as string } };
      }
      if (fields.kind === "createAlternative") {
        const name = requireString(fields, "name");
        if (name.trim()) return { kind, action: { kind: fields.kind, name } };
      }
      throw new Error("Invalid framework history action");
    }
    case "readArtifact":
      return { kind: "readArtifact", ...windowOwner(record) };
    case "readChildHeads":
      return { kind: "readChildHeads" };
    case "readLocalInteraction":
      return { kind: "readLocalInteraction", ...windowOwner(record) };
    case "readViewState":
    case "readConfigState":
    case "readDraftState":
    case "readWindowConfigState":
      return { kind };
    case "readHistoryPatch":
    case "readConflictState":
      return { kind };
    case "historyVerb": {
      const args = record.args;
      if (!args || typeof args !== "object" || Array.isArray(args)) throw new Error("history verb arguments are not an object");
      return { kind, verb: requireString(record, "verb"), args: args as Record<string, unknown> };
    }
    case "readDecodedState":
    case "readSnapshotPack":
      return { kind, query: record.query };
    case "resolveConflict":
      return { kind, conflictId: requireString(record, "conflictId"), resolution: requireOrdinal(record, "resolution", 1) };
    case "setMergePolicy":
      return { kind, policy: requireOrdinal(record, "policy", 2) };
    case "viewRun":
      return Object.hasOwn(record, "modeId") ? { kind, modeId: requireString(record, "modeId") } : { kind, capabilityId: requireString(record, "capabilityId"), input: record.input };
    case "pureCommand": {
      if (Object.hasOwn(record, "expectedDocumentWitness") || Object.hasOwn(record, "expected_document_witness")) throw new Error("Document witness admission is not wired for this shell channel");
      return { kind: "pureCommand", capabilityId: requireString(record, "capabilityId"), input: record.input, ...(record.context == null ? {} : { context: parseResolvedPluginViewState(record.context) }), ...windowOwner(record) };
    }
    case "transactionPrepare": {
      const ops = (record.ops ?? {}) as Record<string, unknown>;
      const origin = (record.origin ?? {}) as Record<string, unknown>;
      return {
        kind: "transactionPrepare",
        txnId: requireString(record, "txnId"),
        ops: { document: lanes(ops.document), config: lanes(ops.config), draft: lanes(ops.draft) },
        origin: { kind: "agent", principal: requireString(origin, "principal"), invocationId: requireString(origin, "invocationId") },
      };
    }
    case "approveReplacement":
      return { kind: "approveReplacement", txnId: requireString(record, "txnId") };
    case "transactionCommit":
      return { kind: "transactionCommit", txnId: requireString(record, "txnId") };
    case "transactionRollback":
      return { kind: "transactionRollback", txnId: requireString(record, "txnId") };
    case "transactionUndo":
      return { kind: "transactionUndo", groupId: requireString(record, "groupId") };
    case "transactionRedo":
      return { kind: "transactionRedo", groupId: requireString(record, "groupId") };
    case "exportMedia":
      return { kind: "exportMedia", port: requireString(record, "port"), document: requireBytes(record, "document"), documentSpr: requireBytes(record, "documentSpr") };
    case "cancel":
      return { kind: "cancel", cancelSeq: BigInt(String(record.cancelSeq ?? "0")) };
    default:
      throw new Error(`shell AppCommand payload declares unknown kind \`${String(kind)}\``);
  }
}

function encodeLanes(ops: ShellPreparedOpsV1): Record<string, string[]> {
  return {
    document: ops.document.map((lane) => encodeChannelBase64(lane)),
    config: ops.config.map((lane) => encodeChannelBase64(lane)),
    draft: ops.draft.map((lane) => encodeChannelBase64(lane)),
  };
}

/** 📤️ Renders one reply frame as this codec's JSON value — the shape the shared fixture pins. */
export function shellAppFrameToJson(frame: ShellAppFrameV1): Record<string, unknown> {
  const version = SHELL_CHANNEL_PAYLOAD_VERSION;
  switch (frame.kind) {
    case "historySnapshot":
      return { version, kind: frame.kind, artifactId: frame.artifactId, headEditId: frame.headEditId, cursor: frame.cursor };
    case "emit":
      return { version, kind: frame.kind, ops: encodeLanes(frame.ops), warnings: [...frame.warnings], ...(frame.output === undefined ? {} : { output: frame.output }) };
    case "transactionPrepared":
    case "transactionRolledBack":
      return { version, kind: frame.kind, txnId: frame.txnId };
    case "transactionCommitted":
      return { version, kind: frame.kind, txnId: frame.txnId, editId: frame.editId, ...(frame.output === undefined ? {} : { output: frame.output }), ...(frame.followUp === undefined ? {} : { followUp: frame.followUp }) };
    case "transactionUndone":
    case "transactionRedone":
      return { version, kind: frame.kind, groupId: frame.groupId };
    case "localInteraction":
      return { version, kind: frame.kind, capture: frame.capture };
    case "state":
      return { version, kind: frame.kind, state: frame.state };
    case "artifact":
      return { version, kind: frame.kind, pack: encodeChannelBase64(frame.pack), spr: encodeChannelBase64(frame.spr) };
    case "childHeads":
      return { version, kind: frame.kind, members: frame.members.map((member) => ({ key: member.key, pack: encodeChannelBase64(member.pack) })) };
    case "snapshotPack":
      return { version, kind: frame.kind, pack: encodeChannelBase64(frame.pack) };
    case "exported":
      return { version, kind: frame.kind, port: frame.port, descriptor: encodeChannelBase64(frame.descriptor), data: encodeChannelBase64(frame.data) };
    case "error":
      return { version, kind: frame.kind, code: frame.code, message: frame.message };
  }
}

/** 📦️ One reply frame as the bytes a `ShellToGateway.appFrames` entry carries. */
export function encodeShellAppFrame(frame: ShellAppFrameV1): Uint8Array {
  return new TextEncoder().encode(JSON.stringify(shellAppFrameToJson(frame)));
}
//#endregion 🔖️Codec
