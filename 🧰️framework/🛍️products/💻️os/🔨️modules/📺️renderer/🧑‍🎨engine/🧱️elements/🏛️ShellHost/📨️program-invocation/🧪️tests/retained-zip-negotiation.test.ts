import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } from "@semio-tech/framework/browser-bundle/action-handoff";
import { decodePackValue } from "@semio-tech/framework/packs";
import { createBrowserActorAppCommandRequestV1 } from "../../../../../../../../../🔨️modules/🌐️browser-bundle/🎯️action-handoff/🎛️command/🟦️.ts";
import { decodeAppCommand } from "../../../../../../../../../🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import { expect, test } from "bun:test";
import type { ActionInvocation, CommandInvocation } from "@semio-tech/framework";
import { browserMediaInvocationV1 } from "../download-negotiation.ts";
import fixture from "./retained-zip-negotiation.json";

test("the browser negotiates retained ZIP only on the exact hidden command declaration", () => {
  for (const row of fixture.variants) {
    const command: CommandInvocation = {
      address: {
        owner: { app: { pluginId: fixture.pluginId, appId: row.foreign ? "another-app" : fixture.appId } },
        commandId: row.otherCommand ? "exportOther" : fixture.commandId,
      },
      arguments: { note: "preserved", [fixture.argument]: "caller-supplied" },
    };
    const owner = {
      pluginId: fixture.pluginId,
      app: {
        id: fixture.appId,
        commands: [{ id: fixture.commandId, args: row.declared
          ? [{ id: fixture.argument, presentation: { kind: row.hidden ? "hidden" : "segmented" } }] : [] }],
      },
    };
    const result = browserMediaInvocationV1(command, owner, { zip: row.available });
    expect(result.address, row.name).toEqual(command.address);
    expect(result.arguments, row.name).toEqual(row.expected === null ? { note: "preserved" } : { note: "preserved", [fixture.argument]: row.expected });
  }
});

test("window action negotiation selects the actual window and keeps the producing revision", () => {
  const action: ActionInvocation = {
    address: { pluginId: fixture.pluginId, appId: fixture.appId, modeId: "edit", windowKindId: "world", windowInstanceId: "world", actionId: fixture.commandId },
    arguments: { windowId: "world" },
    expectedDocumentRevision: "f".repeat(64),
  };
  const declared = { id: fixture.commandId, args: [{ id: fixture.argument, presentation: { kind: "hidden" } }] };
  const target = { pluginId: fixture.pluginId, app: {
    id: fixture.appId,
    windowKinds: [{ id: "board", actions: [declared] }, { id: "world", actions: [] }],
  } };
  expect(browserMediaInvocationV1(action, target, { zip: true })).toBe(action);
  target.app.windowKinds[1]!.actions.push(declared);
  const negotiated = browserMediaInvocationV1(action, target, { zip: true });
  expect(negotiated.expectedDocumentRevision).toBe(action.expectedDocumentRevision);
  expect(negotiated.arguments).toEqual({ windowId: "world", [fixture.argument]: fixture.encoding });
});

test("the signed actor command Pack carries the negotiated argument verbatim", () => {
  const target = { pluginId: fixture.pluginId, app: { id: fixture.appId, commands: [
    { id: fixture.commandId, args: [{ id: fixture.argument, presentation: { kind: "hidden" } }] },
  ] } };
  const unused: CommandInvocation = {
    address: { owner: { app: { pluginId: fixture.pluginId, appId: fixture.appId } }, commandId: fixture.commandId },
    arguments: {},
  };
  const invocation = browserMediaInvocationV1(unused, target, { zip: true });
  const request = createBrowserActorAppCommandRequestV1({
    scope: { spaceId: "space", documentId: "document" },
    verifiedSurfaceId: "surface", activationGeneration: "4", instanceId: 0,
    appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, surfaceRevision: 17, actionSequence: 6,
  }, invocation, { locale: "en" });
  if (request.payload.kind !== "app-command") throw new Error("expected reserved app command");
  const decoded = decodeAppCommand(Uint8Array.from(request.payload.bytes));
  if (!("Command" in decoded)) throw new Error("expected command frame");
  const packed = decodePackValue(Uint8Array.from(decoded.Command.command));
  expect(packed).toEqual({ address: unused.address, arguments: { [fixture.argument]: fixture.encoding } });
});

test("picker negotiation removes caller input and uses only the addressed hidden declaration", () => {
  const field = "retainedMeshTransport";
  const encoding = "retained-mesh-original-v1";
  for (const row of fixture.variants) {
    const action: CommandInvocation = {
      address: {
        owner: { app: { pluginId: fixture.pluginId, appId: row.foreign ? "another-app" : fixture.appId } },
        commandId: row.otherCommand ? "openOther" : "openImportMesh",
      },
      arguments: { note: "preserved", [field]: "caller-supplied" },
    };
    const owner = {
      pluginId: fixture.pluginId,
      app: { id: fixture.appId, commands: [{ id: "openImportMesh", args: row.declared
        ? [{ id: field, presentation: { kind: row.hidden ? "hidden" : "segmented" } }] : [] }] },
    };
    const result = browserMediaInvocationV1(action, owner, { mesh: row.available });
    expect(result.arguments, row.name).toEqual(row.expected === null ? { note: "preserved" } : { note: "preserved", [field]: encoding });
  }
});

test("retained byte ranges are negotiated only for the exact hidden action and signed host", () => {
  const field = "retainedByteRangeTransport";
  for (const row of fixture.variants) {
    const action: ActionInvocation = {
      address: { pluginId: row.foreign ? "another-plugin" : fixture.pluginId, appId: fixture.appId, modeId: "edit", windowKindId: "world", windowInstanceId: "world", actionId: row.otherCommand ? "exportOther" : "exportBrepSource" },
      arguments: { note: "preserved", [field]: "caller-supplied" },
    };
    const owner = {
      pluginId: fixture.pluginId,
      app: { id: fixture.appId, windowKinds: [{ id: "world", actions: [{ id: "exportBrepSource", args: row.declared
        ? [{ id: field, presentation: { kind: row.hidden ? "hidden" : "segmented" } }] : [] }] }] },
    };
    const accepted = browserMediaInvocationV1(action, owner, { byteRange: row.available });
    expect(accepted.arguments, row.name).toEqual(row.expected === null ? { note: "preserved" } : { note: "preserved", [field]: "retained-byte-range-v1" });
  }
});
