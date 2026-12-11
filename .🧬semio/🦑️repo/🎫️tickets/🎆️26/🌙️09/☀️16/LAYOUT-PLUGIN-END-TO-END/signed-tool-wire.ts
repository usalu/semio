import assert from "node:assert/strict";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } from "@semio-tech/framework/browser-bundle/action-handoff";
import { BrowserActorActionMailboxV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import { decodeBackboneWorkerRequest, encodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { decodePackValue } from "@semio-tech/framework/packs";
import { browserActorActionDisposition, browserActorAppCommandV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧩️actor-wire-helpers/🟦️.ts";
import { decodeAppCommand } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import type { ActionInvocation, PluginViewState } from "@semio-tech/framework";

const rows = JSON.parse(readFileSync(new URL("./signed-tool-wire.json", import.meta.url), "utf8")) as readonly {
  plugin: string; window: string; view: string; activation: "tool" | "utility"; value: string | null; accepted: boolean;
}[];
const verify = new Ajv().compile({
  type: "array", minItems: 4, items: {
    type: "object", properties: { plugin: { type: "string" }, window: { type: "string" }, view: { type: "string" }, activation: { enum: ["tool", "utility"] }, value: { type: ["string", "null"] }, accepted: { type: "boolean" } },
    required: ["plugin", "window", "view", "activation", "value", "accepted"], additionalProperties: false,
  },
});
assert.ok(verify(rows), JSON.stringify(verify.errors));
const owner = {
  scope: {spaceId:"test-space",documentId:"layout"}, verifiedSurfaceId: "layout-blueprint",
  appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, activationGeneration: "4", instanceId: 0, surfaceRevision: 3,
} as const;
const fields = { package: { pluginId: "layout" }, surface: { appId: "editor", windowKindId: "blueprint" } } as Parameters<typeof browserActorAppCommandV1>[1];
const windows = new Set(["blueprint", "other"]);
const mailbox = new BrowserActorActionMailboxV1(request => {
  const received = decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({ ...request, clientInstanceId: "e00f08f5-55d2-485f-87fd-03291e7bac45" }));
  assert.equal(received.kind, "browser-actor-action");
  const { clientInstanceId: _, ...command } = received;
  let admitted;
  try {
    admitted = browserActorAppCommandV1(command, fields, windows);
  } catch {
    assert.ok(mailbox.settle(browserActorActionDisposition(command, "rejected", 0, null, [], "action-owner-mismatch")));
    return;
  }
  assert.equal(admitted.surfaceKey, "blueprint");
  assert.ok(admitted.actionId === "setActiveTool" || admitted.actionId === "setActiveUtility");
  const unpacked = decodeAppCommand(admitted.bytes);
  assert.ok("Command" in unpacked);
  const decoded = decodePackValue(Uint8Array.from(unpacked.Command.command));
  const view = decodePackValue(Uint8Array.from(unpacked.Command.view_state));
  assert.ok(decoded && typeof decoded === "object" && "arguments" in decoded);
  assert.ok(view && typeof view === "object" && "windowId" in view);
  assert.equal(view.windowId, "blueprint");
  assert.ok("activeToolId" in view);
  const arguments_ = decoded.arguments as {toolId?: string | null; utilityId?: string | null};
  if (admitted.actionId === "setActiveTool") {
    assert.equal(view.activeToolId, arguments_.toolId);
  } else {
    assert.equal(view.activeToolId, "shapeRect");
    assert.ok("activeUtilityId" in view);
    assert.equal(view.activeUtilityId, arguments_.utilityId);
  }
  assert.ok(mailbox.settle(browserActorActionDisposition(command, "guest-applied", 0, null)));
});
try {
  for (const row of rows) {
    const tool = row.activation === "tool";
    const activation = tool ? { toolId: row.value } : { utilityId: row.value };
    const invocation: ActionInvocation = { address: { pluginId: row.plugin, appId: "editor", actionId: tool ? "setActiveTool" : "setActiveUtility", modeId: "edit", windowKindId: row.window, windowInstanceId: row.window }, arguments: { ...activation, windowId: row.window } };
    const view = { windowId: row.view, activeWindowKindId: row.view, activeModeId: "edit", activeToolId: tool ? row.value ?? undefined : "shapeRect", activeUtilityId: tool ? undefined : row.value ?? undefined } as PluginViewState;
    const accepted = await mailbox.dispatchCommand(owner, invocation, view).then(() => true, error => { if (row.accepted) throw error; return false; });
    assert.equal(accepted, row.accepted, JSON.stringify(row));
  }
} finally {
  mailbox.close();
}
console.log("Signed Layout activation wire passed six neutral owner and view cases");
