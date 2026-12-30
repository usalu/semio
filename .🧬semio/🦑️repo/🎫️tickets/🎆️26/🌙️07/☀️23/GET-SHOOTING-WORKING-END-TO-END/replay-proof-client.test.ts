import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { ReplayCoverageClient } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🧮️replay-coverage/client.ts";
import type { ReplyLedger } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/📮️reply-ledger/🟦️.ts";
import type { AppCommandValue, AppFrameValue, ReplayReplyBody } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";
import { encodeBackboneMessage, parseDocumentBackboneTransportMessage } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import fixture from "./replay-proof-client.json" with { type: "json" };

for (const staleAcknowledgement of [false, true]) test(staleAcknowledgement
  ? "archive proof refuses a stale acknowledgement and retires the admitted operation"
  : "a retained retraction does not prevent ordinary replay frames receiving archive proof", async () => {
  using oracle = new Database(":memory:");
  oracle.run("CREATE TABLE covered (mutation_id TEXT PRIMARY KEY)");
  for (const id of fixture.coveredOrdinaryMutationIds) oracle.run("INSERT INTO covered VALUES (?)", [id]);
  const frames = fixture.frames.map(frame => frame.kind === "retract"
    ? encodeBackboneMessage({ kind: "retract", mutationIds: frame.mutationIds! })
    : encodeBackboneMessage({ kind: "mutations", envelopes: Uint8Array.from(Buffer.from(frame.payloadHex!, "hex")) }));
  const commands: string[] = [];
  let next = 30;
  let operation = 0n;
  let covered = false;
  let cancelled = false;
  let stale = staleAcknowledgement;
  const generation = 1n;
  const ledger = {
    nextSeq: () => next++,
    send: async (command: AppCommandValue): Promise<readonly AppFrameValue[]> => {
      if (!("ReplayCoverage" in command)) throw new Error("Expected replay coverage command");
      const { seq, action } = command.ReplayCoverage;
      const { kind } = action;
      commands.push(kind);
      if (kind === "begin") {
        expect(action.document).toBe(fixture.document);
        expect(action.inspection).toBe(BigInt(fixture.inspection));
        operation = seq;
        covered = false;
      }
      if (kind === "append") {
        const request = parseDocumentBackboneTransportMessage(action.chunk);
        if (request.kind !== "batch") throw new Error("Expected an ordinary mutation batch");
        covered = request.envelopes.every(envelope =>
          envelope.document_id === fixture.document && oracle.query("SELECT mutation_id FROM covered WHERE mutation_id = ?").get(envelope.mutation_id) !== null);
      }
      if (kind === "cancel") cancelled = true;
      const scope = { operation, generation };
      const reply: ReplayReplyBody = kind === "append" ? { kind, ...scope, acceptedBytes: action.chunk.length }
        : kind === "poll" ? { kind, ...scope, state: cancelled ? "cancelled" : "ready", completed: 1n, total: 1n }
        : kind === "read" ? { kind, ...scope, offset: action.offset, indices: covered ? [0] : [], done: true }
        : { kind, ...scope };
      if (kind === "acknowledge" && stale) {
        stale = false;
        return [{ ReplayCoverage: { in_reply_to: seq - 1n, reply } }];
      }
      return [{ ReplayCoverage: { in_reply_to: seq, reply } }];
    },
  } as unknown as ReplyLedger;
  const client = new ReplayCoverageClient(ledger, 7, "shooting");
  const result = client.read(fixture.document, fixture.inspection, frames);
  if (staleAcknowledgement) {
    await expect(result).rejects.toThrow("reply sequence or kind mismatch");
    expect(commands).toEqual([...fixture.commandsPerProof, ...fixture.commandsAfterStaleAcknowledgement]);
  } else {
    expect(await result).toEqual(fixture.coveredIndices);
    expect(commands).toEqual(fixture.coveredIndices.flatMap(() => fixture.commandsPerProof));
  }
});
