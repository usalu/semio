import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { acceptedAction } from "./signed-drawing-mailbox.mjs";
const rows = JSON.parse(readFileSync(new URL("./signed-drawing-mailbox-cases.json", import.meta.url)));
for (const row of rows) {
  const request = { kind: "browser-actor-action", scope: row.scope, verifiedSurfaceId: "surface", appChannelVersion: 1, activationGeneration: "2", instanceId: 0, surfaceRevision: 3, actionSequence: 4, clientInstanceId: "client" };
  const reply = { ...request, kind: "browser-actor-action-result", outcome: row.reply, actionSequence: row.same ? 4 : 5 };
  assert.equal(acceptedAction(request, reply, { spaceId: "s", documentId: "d" }), row.accepted, row.name);
}
const owner = { kind: "browser-actor-action", scope: {spaceId:"s",documentId:"d"}, verifiedSurfaceId:"surface", appChannelVersion:1, activationGeneration:"2", instanceId:0, surfaceRevision:3, actionSequence:4, clientInstanceId:"client" };
const reply = { ...owner, kind:"browser-actor-action-result", outcome:"guest-applied" };
for (const field of ["verifiedSurfaceId", "appChannelVersion", "activationGeneration", "instanceId", "surfaceRevision", "actionSequence", "clientInstanceId"]) {
  assert.equal(acceptedAction(owner, { ...reply, [field]: undefined }, owner.scope), false, field);
}
console.log("Signed Drawing mailbox cases passed");
