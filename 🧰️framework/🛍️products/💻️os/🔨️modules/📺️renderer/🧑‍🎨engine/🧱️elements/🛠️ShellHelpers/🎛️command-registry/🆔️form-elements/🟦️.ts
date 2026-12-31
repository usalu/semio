/** 🪪️ Projects a command address key into its staged form’s element IDs. */
export function commandFormElementIdsV1(commandKey: string) {
  const elementKey = commandKey.replaceAll(":", ".");
  return { elementKey, executeId: `command-${elementKey}-execute`, argumentPrefix: `command.${elementKey}.arg.` };
}
