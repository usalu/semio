import { expect, test } from "bun:test";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, type BrowserActorActionResultV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { ActorMutationBarrierV1 } from "../../🛑️mutation-barrier/🟦️.ts";
import { ActorPublicationReceiptsV1 } from "../publication-receipts.ts";
import cases from "./publication-receipts.json";

const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "surface", appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, activationGeneration: "2", instanceId: 0, surfaceRevision: 3, actionSequence: 4 } as const;
const reply: BrowserActorActionResultV1 = { ...owner, kind: "browser-actor-action-result", outcome: "guest-applied", mutationCount: 0, commit: null, hostEffects: [], historyPatches: [] };

for (const row of cases) test(`only the exact posted reply can report ${row.status}`, async () => {
  const barrier = new ActorMutationBarrierV1(2);
  const receipts = new ActorPublicationReceiptsV1(1);
  const child = {};
  const root = barrier.admit()!;
  const receipt = { ...owner, kind: "browser-actor-publication-receipt" as const, clientInstanceId: "editor", status: row.status as "applied" | "unavailable" };
  receipts.begin(child, owner, receipt.clientInstanceId, root.hold());
  root.finish(true);
  const pause = barrier.pause()!;
  expect(barrier.admit()).toBeNull();
  expect(receipts.receive(child, receipt)).toBe(false);
  receipts.posted(child, reply, receipt.clientInstanceId);
  expect(receipts.receive({}, receipt)).toBe(false);
  expect(receipts.receive(child, { ...receipt, surfaceRevision: 4 })).toBe(false);
  expect(receipts.receive(child, { ...receipt, clientInstanceId: "other" })).toBe(false);
  expect(receipts.receive(child, receipt)).toBe(true);
  expect(receipts.receive(child, receipt)).toBe(false);
  expect(await pause.wait(new AbortController().signal)).toBe(row.ready);
  pause.release();
  receipts.close();
});
