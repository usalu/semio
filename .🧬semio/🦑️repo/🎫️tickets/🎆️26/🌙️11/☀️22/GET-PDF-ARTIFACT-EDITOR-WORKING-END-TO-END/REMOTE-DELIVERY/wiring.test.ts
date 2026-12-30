/** 🔌️ The real worker state, event posting, receipt intake and wire codec of the patched tree. */
import { expect, test } from "bun:test";
const tree = `${process.env.TREE}/🧰️framework`, worker = `${tree}/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker`;
const posted: any[] = [];
(globalThis as any).self ??= globalThis;
(globalThis as any).postMessage = (value: any) => posted.push(value);
const { artifacts, emitEvent } = await import(`${worker}/🧾️document-state/🟦️.ts`);
const { newArtifactState, handleLocalMsg } = await import(`${worker}/♻️artifact-lifecycle/🟦️.ts`);
const { decodeBackboneWorkerResponse, encodeBackboneMessage } = await import("@semio-tech/framework/backbone");
const { parseArtifactActorMsg, wireArtifactActorMsg } = await import(`${tree}/🔨️modules/🛰️backbone/🎭️artifact-actor/🟦️.ts`);

const clientInstanceId = crypto.randomUUID();
const events = () => posted.map(value => decodeBackboneWorkerResponse(value.wire) as any).map(response => response.event);

test("the worker lends 64 messages, holds the rest, shows it and sends them on receipts", async () => {
  const channel = new BroadcastChannel("wiring");
  const state = newArtifactState({ documentId: "document", schema: "schema", actor: "actor", bindings: [] } as never, "document", channel, clientInstanceId);
  const message = encodeBackboneMessage({ kind: "retract", mutationIds: ["a"] });
  for (let index = 0; index < 70; index++) emitEvent(state, { kind: "documentBackbone", message });
  expect(events().filter(event => event.kind === "documentBackbone").length).toBe(64);
  expect(events().at(-1)).toMatchObject({ kind: "status", remote: { kind: "connecting" } });
  const receipt = encodeBackboneMessage({ kind: "ack", opIds: [] });
  const request = parseArtifactActorMsg(wireArtifactActorMsg({ kind: "documentBackbone", message: receipt }) as never) as any;
  expect(request.message).toEqual(receipt);
  for (let index = 0; index < 70; index++) await handleLocalMsg(state, request);
  expect(events().filter(event => event.kind === "documentBackbone").length).toBe(70);
  expect(events().at(-1)).toMatchObject({ kind: "status", remote: { kind: "detached" } });
  expect(state.documentFeed.behind).toBe(false);
  channel.close();
});

test("a backlog past its bound fails the document visibly and ends the worker's connection", () => {
  const channel = new BroadcastChannel("overflow");
  const state = newArtifactState({ documentId: "document", schema: "schema", actor: "actor", bindings: [] } as never, "document", channel, clientInstanceId);
  const message = encodeBackboneMessage({ kind: "retract", mutationIds: ["a".repeat(100_000)] });
  artifacts.set("document", state);
  posted.length = 0;
  for (let index = 0; index < 200; index++) emitEvent(state, { kind: "documentBackbone", message });
  expect(posted.map(value => (decodeBackboneWorkerResponse(value.wire) as any).kind)).toContain("artifact-bootstrap-failed");
  expect(state.docAbort.signal.aborted).toBe(true);
  channel.close();
});
