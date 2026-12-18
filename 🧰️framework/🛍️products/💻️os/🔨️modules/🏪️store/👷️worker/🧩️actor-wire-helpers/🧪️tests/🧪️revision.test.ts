import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createBrowserActorAppCommandRequestV1 } from "../../../../../../../🔨️modules/🌐️browser-bundle/🎯️action-handoff/🎛️command/🟦️.ts";
import schema from "../../../../../../../🔨️modules/🎠️kernel/🧬️schema/🔣️pure-command/🔣️.json";
import { browserActorAppCommandV1 } from "../🟦️.ts";
import fixture from "./🔣️secondary.json";
import cases from "./🔣️revision.json";

const { pluginId, appId, modeId, windowKindId, windowInstanceId, actionId, ...owner } = fixture;
const addresses = {
  action: { pluginId, appId, modeId, windowKindId, windowInstanceId, actionId },
  command: { owner: { plugin: { pluginId } }, commandId: "read" },
};
const view = { locale: "en", terminology: "native", windowId: windowInstanceId, activeWindowKindId: windowKindId, windowInstances: [{ id: windowKindId, windowKindId }, { id: windowInstanceId, windowKindId }] };
const lease = { surface: { windowKindId, appId }, package: { pluginId } };
const ajv = new Ajv({ strict: false });
const validators = {
  action: ajv.compile({ $defs: schema.$defs, $ref: "#/$defs/ActionInvocation" }),
  command: ajv.compile({ $defs: schema.$defs, $ref: "#/$defs/CommandInvocation" }),
};

cases.forEach(({ kind, fields, admitted }, index) => {
  test(`mounted revision fixture ${index + 1} (${kind})`, () => {
    const key = kind as keyof typeof addresses;
    const invocation = { address: addresses[key], arguments: {}, ...fields };
    expect(validators[key](invocation)).toBe(admitted);
    const request = createBrowserActorAppCommandRequestV1(owner as never, invocation as never, { ...view, windowId: key === "action" ? windowInstanceId : windowKindId } as never);
    const admit = () => browserActorAppCommandV1(request, lease as never, new Set([windowKindId]));
    if (admitted) expect(Array.from(admit().bytes)).toEqual(request.payload.kind === "app-command" ? request.payload.bytes : []);
    else expect(admit).toThrow(/invalid command invocation|invalid expected document revision/);
  });
});
