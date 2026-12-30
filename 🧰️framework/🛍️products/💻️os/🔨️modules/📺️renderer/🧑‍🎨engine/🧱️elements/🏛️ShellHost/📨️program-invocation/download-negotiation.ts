import type { ActionInvocation, CommandInvocation } from "@semio-tech/framework";
import { parseHubProgramIdV1 } from "@semio-tech/framework/plugin-module/hub-source/resolution";
import { RETAINED_ZIP_ENCODING } from "../⚡️host-effects/📤️export-effects/🗜️retained-zip/🟦️.ts";
import { declaredProgramCommandV1, type ProgramDispatchOwnerV1 } from "./🟦️.ts";

const transports = [
  ["zip", "retainedZipTransport", RETAINED_ZIP_ENCODING],
  ["mesh", "retainedMeshTransport", "retained-mesh-original-v1"],
] as const;
type BrowserMediaAvailability = Readonly<{ zip?: boolean; mesh?: boolean }>;

/** 🧷️ Supplies the browser transport only for an exact hidden manifest declaration on the addressed command. */
export function browserMediaInvocationV1<T extends ActionInvocation | CommandInvocation>(
  invocation: T,
  target: ProgramDispatchOwnerV1,
  available: BrowserMediaAvailability,
): T {
  const { address } = invocation;
  const pluginId = parseHubProgramIdV1(target.pluginId)?.pluginId ?? target.pluginId;
  const owner = pluginId === target.pluginId ? target : { ...target, pluginId };
  const command = "commandId" in address
    ? typeof address.owner === "object"
      ? declaredProgramCommandV1({ commandAddress: { owner: address.owner, commandId: address.commandId } }, target) ?? declaredProgramCommandV1({ commandAddress: { owner: address.owner, commandId: address.commandId } }, owner)
      : undefined
    : address.pluginId === pluginId && address.appId === target.app.id
      ? target.app.windowKinds?.find(kind => kind.id === address.windowKindId)?.actions?.find(action => action.id === address.actionId)
        ?? target.app.actions?.find(action => action.id === address.actionId)
      : undefined;
  let args: Record<string, unknown> | undefined;
  for (const [kind, field, value] of transports) {
    const declared = command?.args?.some(argument => argument.id === field && argument.presentation?.kind === "hidden");
    const negotiated = available[kind] === true && declared;
    if (!negotiated && !Object.hasOwn(invocation.arguments, field)) continue;
    args ??= { ...invocation.arguments };
    if (negotiated) args[field] = value;
    else delete args[field];
  }
  return args === undefined ? invocation : { ...invocation, arguments: args };
}
