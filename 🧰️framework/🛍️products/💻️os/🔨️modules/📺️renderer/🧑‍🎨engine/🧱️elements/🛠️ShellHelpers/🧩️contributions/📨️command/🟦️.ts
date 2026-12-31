import type { ContributorInstance } from "@semio-tech/framework";
import type { ActiveSession, LoadedProgramState } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { ContributionsReceiverLease } from "../🟦️.ts";

type Command = {
  readonly id: "installWorkshopCatalog" | "setContributions";
  readonly args: readonly string[];
};

function record(value: unknown): Record<string, unknown> | undefined {
  return value !== null && typeof value === "object" && !Array.isArray(value) ? value as Record<string, unknown> : undefined;
}

/** 🧩️ Resolves the receiver from the mounted app's declared argument contract. */
export function appContributionCommandV1(app: { readonly id: string; readonly commands?: unknown }): Command | undefined {
  const commands: readonly unknown[] = Array.isArray(app.commands) ? app.commands : [];
  let textReceiver: Command | undefined;
  for (const candidate of commands) {
    const command = record(candidate);
    const args: readonly unknown[] = Array.isArray(command?.args) ? command.args : [];
    const names = args.flatMap(arg => {
      const id = record(arg)?.id;
      return typeof id === "string" ? [id] : [];
    });
    if (command?.id === "installWorkshopCatalog" && args.some(arg => {
      const definition = record(arg);
      const schema = record(definition?.schema);
      return definition?.id === "entries" && schema?.kind === "array" && record(schema.items)?.kind === "object";
    })) return { id: command.id, args: names };
    if (command?.id === "setContributions" && names.includes("json")) textReceiver ??= { id: command.id, args: names };
  }
  return textReceiver;
}

/** 📦️ A catalog crosses as individual entries. A JSON command receives only the fields it declares. */
export function contributionCommandArgumentsV1(command: Command, json: string): Readonly<Record<string, unknown>> {
  if (command.id === "installWorkshopCatalog") {
    const entries: unknown = JSON.parse(json);
    if (!Array.isArray(entries)) throw new TypeError("contributions.invalid-catalog");
    return { entries };
  }
  const args: Record<string, unknown> = { json };
  if (command.args.includes("page")) args.page = 0;
  if (command.args.includes("pageCount")) args.pageCount = 1;
  return args;
}

/** 🎟️ Captures the exact mounted receivers of one parent and detects replacement while a command waits. */
export function hostedContributionReceiversV1(
  parent: Pick<ActiveSession, "pluginId" | "instanceId">,
  mounts: ReadonlyMap<string, ContributorInstance>,
  programs: readonly LoadedProgramState[],
): readonly { readonly session: ActiveSession; readonly lease: ContributionsReceiverLease }[] {
  const prefix = `${parent.pluginId}:${parent.instanceId}:`;
  return [...mounts].flatMap(([slot, mount]) => {
    const { handle, pluginId, instanceId, viewState } = mount;
    if (!mount.ownerId.startsWith(prefix) || instanceId === undefined || !viewState) return [];
    const program = programs.find(entry => entry.handle === handle && entry.handle.pluginId === pluginId);
    const app = program?.manifest.apps.find(candidate => candidate.id === mount.appId);
    if (!app || !appContributionCommandV1(app)) return [];
    return [{
      session: { pluginId, app, instanceId, viewState },
      lease: { owner: mount, isCurrent: () => mounts.get(slot) === mount && mount.instanceId === instanceId },
    }];
  });
}
