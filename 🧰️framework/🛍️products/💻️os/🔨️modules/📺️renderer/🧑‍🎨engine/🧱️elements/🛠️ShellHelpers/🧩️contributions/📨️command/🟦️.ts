import type { AppDefinition } from "@semio-tech/framework";

type Command = NonNullable<AppDefinition["commands"]>[number];

/** 🧩️ Resolves the contribution receiver from the app's own command declarations. */
export function appContributionCommandV1(app: AppDefinition): Command | undefined {
  const commands = app.commands ?? [];
  return commands.find(command => command.id === "installWorkshopCatalog" && command.args?.some(arg => arg.id === "entries"))
    ?? commands.find(command => command.id === "setContributions" && command.args?.some(arg => arg.id === "json"));
}

/** 📦️ A catalog crosses as individual entries. A JSON command receives only the fields it declares. */
export function contributionCommandArgumentsV1(command: Command, json: string): Readonly<Record<string, unknown>> {
  if (command.id === "installWorkshopCatalog") {
    const entries: unknown = JSON.parse(json);
    if (!Array.isArray(entries)) throw new TypeError("contributions.invalid-catalog");
    return { entries };
  }
  if (command.id !== "setContributions") throw new TypeError("contributions.unknown-command");
  const args: Record<string, unknown> = { json };
  for (const arg of command.args ?? []) {
    if (arg.id === "page") args.page = 0;
    if (arg.id === "pageCount") args.pageCount = 1;
  }
  return args;
}
