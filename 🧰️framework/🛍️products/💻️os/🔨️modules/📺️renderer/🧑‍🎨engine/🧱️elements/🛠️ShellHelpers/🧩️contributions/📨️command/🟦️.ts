import type { AppDefinition, ContributorInstance } from "@semio-tech/framework";
import type { ActiveSession, LoadedProgramState } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { ContributionsReceiverLease } from "../🟦️.ts";

export type AppContributionCommand =
  | { readonly id: "installWorkshopCatalog" }
  | { readonly id: "setContributions"; readonly pageRun: boolean };

/** 🧩️ Resolves the mounted app's declared contribution receiver. */
export function appContributionCommandV1(app: Pick<AppDefinition, "commands">): AppContributionCommand | undefined {
  const commands = app.commands ?? [];
  const catalog = commands.find((command) => command.id === "installWorkshopCatalog");
  const entries = catalog?.args?.find((arg) => arg.id === "entries");
  if (entries?.schema?.kind === "array" && entries.schema.items?.kind === "object") return { id: "installWorkshopCatalog" };
  const text = commands.find((command) => command.id === "setContributions");
  if (text) return { id: "setContributions", pageRun: text.args?.some((arg) => arg.id === "pageCount") ?? false };
}

/** 📦️ Keeps a structured catalog's entries separately releasable in the mounted command Pack. */
export function contributionCommandArgumentsV1(command: AppContributionCommand, json: string): Readonly<Record<string, unknown>> {
  if (command.id === "installWorkshopCatalog") {
    const entries: unknown = JSON.parse(json);
    if (!Array.isArray(entries)) throw new TypeError("The Workshop catalog must be an array of contribution entries");
    return { entries };
  }
  return command.pageRun ? { json, page: 0, pageCount: 1 } : { json };
}

/** 🪟️ Resolves hosted contribution receivers from their mounted slot and program owner. */
export function hostedContributionReceiversV1(
  owner: Pick<ActiveSession, "pluginId" | "instanceId">,
  mounts: ReadonlyMap<string, ContributorInstance>,
  loaded: readonly LoadedProgramState[],
): readonly { readonly session: ActiveSession; readonly lease: ContributionsReceiverLease }[] {
  const ownerPrefix = `${owner.pluginId}:${owner.instanceId}:`;
  return [...mounts].flatMap(([slot, contributor]) => {
    const { pluginId, appId, instanceId, viewState } = contributor;
    if (!contributor.ownerId.startsWith(ownerPrefix) || instanceId === undefined || !viewState) return [];
    const program = loaded.find(entry => entry.handle.pluginId === pluginId && entry.handle === contributor.handle);
    const app = program?.manifest.apps.find(candidate => candidate.id === appId);
    if (!app || !appContributionCommandV1(app)) return [];
    const isCurrent = () => mounts.get(slot) === contributor;
    return [{ session: { pluginId, instanceId, app, viewState }, lease: { owner: contributor, isCurrent } }];
  });
}
