/** 🧯️ LAW: a guest batch the document port cannot decode is refused out loud, never dropped silently.
 * @see ../../🟦️.ts */
import { afterAll, expect, it } from "bun:test";
import { encodeBackboneMessage } from "../../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { encodeDocumentBackboneEnvelopeBatchExact } from "@semio-tech/framework-replication";
import { artifacts, setWorkerPostTestSink } from "../../../🧾️document-state/🟦️.ts";
import { handleLocalMsg, newArtifactState } from "../../🟦️.ts";

const posted: unknown[] = [];
setWorkerPostTestSink((message) => posted.push(message));
afterAll(() => setWorkerPostTestSink(null));

it("tells the shell why an edit past the port's limit was not taken", async () => {
  const message = encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact([{ mutation_id: "e".repeat(300), document_id: "document", actor: "actor", dependencies: [], observed: null, target: [], diff: { schema: "demo/v1", payload: new Uint8Array() }, inverse: { schema: "demo/v1", payload: new Uint8Array() }, timestamp: { actor: 1n, physical_ms: 1n, logical: 0n }, transaction: null, verb: null, line: null }]) });
  const state = newArtifactState({ documentId: "document", schema: "test.document", actor: "actor", bindings: [], watchExternal: false }, "refused-edit", new BroadcastChannel("refused-edit"), "client");
  artifacts.set(state.runtimeKey, state);
  try {
    await handleLocalMsg(state, { kind: "documentBackbone", message });
    expect(JSON.stringify(posted)).toContain("local.backbone-capacity");
  } finally {
    artifacts.delete(state.runtimeKey);
    state.channel.close();
  }
});
