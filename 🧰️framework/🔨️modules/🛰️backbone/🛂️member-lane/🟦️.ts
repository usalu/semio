/** 🛂️ Scoped worker member admission, without enabling a transport. */
import { decodeDocumentBackboneEnvelopeBatchExact } from "../../📡️replication/📦️packages/🟦️typescript/🟦️.ts";
import { decodeBackboneMessage } from "../🔀️message/🟦️.ts";

export type MemberDocumentLane = Readonly<{ kind: "member"; parent: string; owner: string; slot: string; childId: string }>;
export type ScopedMemberBackbonePort = Readonly<{
  assertCurrent(): void;
  resolveArtifactId(lane: MemberDocumentLane): string | null;
  dispatch(lane: MemberDocumentLane, message: Uint8Array): void;
}>;

/** 🧷️ Validates one exact member against the current parent and trusted composition before delivery. */
export function dispatchScopedMemberBackbone(parent: string, bytes: Uint8Array, port: ScopedMemberBackbonePort): void {
  port.assertCurrent();
  const message = bytes.slice();
  const parsed = decodeBackboneMessage(message);
  if (parsed.kind !== "member") throw new Error("member-lane.kind");
  const encoder = new TextEncoder();
  const valid = (value: string, empty: boolean) => typeof value === "string" && (empty || value.length > 0) && encoder.encode(value).length <= 256 && new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(encoder.encode(value)) === value;
  if (!valid(parent, false) || !valid(parsed.owner, true) || !valid(parsed.slot, false) || !valid(parsed.childId, false)) throw new Error("member-lane.identity");
  const lane: MemberDocumentLane = Object.freeze({ kind: "member", parent, owner: parsed.owner, slot: parsed.slot, childId: parsed.childId });
  const artifactId = port.resolveArtifactId(lane);
  if (artifactId === null) throw new Error("member-lane.unauthorized");
  if (!valid(artifactId, false)) throw new Error("member-lane.artifact");
  const envelopes = decodeDocumentBackboneEnvelopeBatchExact(parsed.envelopes);
  if (envelopes.some(envelope => envelope.document_id !== artifactId)) throw new Error("member-lane.scope");
  port.assertCurrent();
  port.dispatch(lane, message);
}
