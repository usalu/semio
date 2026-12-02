import { expect, test } from "bun:test";
import cases from "./cases.json" with { type: "json" };
import securityCases from "../../../🛍️products/💻️os/🔨️modules/🛢️db/🔒️security/🧪️tests/🧫️fixtures/document-lane.json" with { type: "json" };
import { encodeDocumentBackboneEnvelopeBatchExact } from "../../📡️replication/📦️packages/🟦️typescript/🟦️.ts";
import { encodeBackboneMessage } from "../🔀️message/🟦️.ts";
import { dispatchScopedMemberBackbone } from "./🟦️.ts";

for (const row of cases.cases) test(row.id, () => {
  const envelope = { mutation_id: "m", document_id: row.document, actor: "actor", dependencies: [], observed: null, target: [], diff: { schema: "x", payload: Uint8Array.of(0, 255) }, inverse: { schema: "x", payload: new Uint8Array() }, timestamp: { actor: 1n, physical_ms: 2n, logical: 0n }, transaction: null, verb: null, line: null } as const;
  const payload = encodeDocumentBackboneEnvelopeBatchExact([envelope]);
  const bytes = encodeBackboneMessage({ kind: "member", owner: row.owner, slot: row.slot, childId: row.childId, envelopes: payload });
  const delivered: Uint8Array[] = [];
  const dispatch = () => dispatchScopedMemberBackbone(cases.parent, bytes, { assertCurrent: () => {}, resolveArtifactId: lane => row.authorized && lane.parent === cases.parent && lane.owner === row.owner && lane.slot === row.slot && lane.childId === row.childId ? row.artifactId : null, dispatch: (_lane, message) => delivered.push(message) });
  if (row.accepted) { dispatch(); expect(delivered).toEqual([bytes]); expect(delivered[0]).not.toBe(bytes); }
  else { expect(dispatch).toThrow(); expect(delivered).toHaveLength(0); }
});

test("stale parent refuses before dispatch", () => {
  const bytes = encodeBackboneMessage({ kind: "member", owner: "", slot: "content", childId: "child", envelopes: Uint8Array.of(0) });
  let delivered = false;
  expect(() => dispatchScopedMemberBackbone("parent", bytes, { assertCurrent: () => { throw Error("stale"); }, resolveArtifactId: () => "child", dispatch: () => { delivered = true; } })).toThrow("stale");
  expect(delivered).toBe(false);
});

for (const row of securityCases.cases.filter(row => row.id === "different-child-artifact" || row.id === "wrong-member-artifact")) test(`shared Hub lane: ${row.id}`, () => {
  const lane = row.lane;
  if (lane.kind !== "member" || row.memberArtifact === undefined) throw Error("fixture member required");
  const envelope = { mutation_id: "m", document_id: row.document, actor: "actor", dependencies: [], observed: null, target: [], diff: { schema: "x", payload: Uint8Array.of(1) }, inverse: { schema: "x", payload: new Uint8Array() }, timestamp: { actor: 1n, physical_ms: 2n, logical: 0n }, transaction: null, verb: null, line: null } as const;
  const bytes = encodeBackboneMessage({ kind: "member", owner: lane.owner!, slot: lane.slot!, childId: lane.childId!, envelopes: encodeDocumentBackboneEnvelopeBatchExact([envelope]) });
  let delivered = false;
  const dispatch = () => dispatchScopedMemberBackbone(lane.parent, bytes, { assertCurrent: () => {}, resolveArtifactId: () => row.memberArtifact!, dispatch: () => { delivered = true; } });
  if (row.valid) { dispatch(); expect(delivered).toBe(true); }
  else { expect(dispatch).toThrow("member-lane.scope"); expect(delivered).toBe(false); }
});
